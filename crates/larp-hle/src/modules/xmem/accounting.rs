//! Guest backing allocations. Host mirrors, pagefile commit, aliases of an
//! existing page and reservations without commit never add guest bytes.
use std::collections::BTreeMap;
use std::ffi::c_void;
use std::ops::Range;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::{Mutex, OnceLock};

use windows_sys::Win32::Foundation::{GetLastError, SetLastError};
use windows_sys::Win32::System::Memory::{
    MEM_COMMIT, MEM_DECOMMIT, MEM_RELEASE, MEM_RESERVE, VirtualAlloc, VirtualFree,
};

use super::{PAGE, WorkingSet};

#[cfg(test)]
mod tests;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Mode {
    Guest,
    Shadow,
    Legacy,
}

pub(super) fn mode() -> Mode {
    static MODE: OnceLock<Mode> = OnceLock::new();
    *MODE.get_or_init(|| match std::env::var("LARP_XMEM_STATS").as_deref() {
        Ok("legacy" | "0") => Mode::Legacy,
        Ok("shadow") => Mode::Shadow,
        _ => Mode::Guest,
    })
}

// Standard and GPU-optimal *guest* memory have separate budgets on Series X.
// The PC allocation type (including whether it is lazy) does not select one.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Band {
    Standard,
    PreferStandard,
    Gpu,
    PreferGpu,
    Tools,
}

impl Band {
    pub(super) fn from_flags(flags: u64) -> Self {
        if flags & 0x10 != 0 {
            return Self::Tools;
        }
        match flags & 0x380 {
            0x080 => Self::Standard,
            0x280 => Self::Gpu,
            0x380 => Self::PreferGpu,
            _ => Self::PreferStandard,
        }
    }
}

#[derive(Clone, Copy, Default)]
pub(super) struct Usage([usize; 5]);

impl Usage {
    pub(super) fn add(&mut self, band: Band, bytes: usize) {
        self.0[band as usize] += bytes;
    }

    pub(super) fn free_page(&mut self, band: Band) {
        self.0[band as usize] -= PAGE;
    }

    fn report(
        self,
        flags: u32,
        gpu_limit: usize,
        standard_limit: usize,
        pages: usize,
    ) -> WorkingSet {
        // The known prefix only exposes modeled fields for the title
        // partition. Tools are unavailable on retail. Do not write newer
        // page-table fields beyond the 80 bytes that this ABI guarantees.
        if flags & 1 == 0 {
            return WorkingSet::default();
        }
        let [std, prefer_std, gpu, prefer_gpu, _tools] = self.0;
        let prefer_gpu_used = prefer_gpu.min(gpu_limit.saturating_sub(gpu));
        let spill = prefer_std.saturating_sub(standard_limit.saturating_sub(std));
        WorkingSet {
            title_limit: standard_limit + gpu_limit,
            title_used: std + prefer_std + gpu + prefer_gpu,
            physical_pages: pages as u32,
            gpu_optimal_limit: gpu_limit,
            gpu_optimal_used: (gpu + prefer_gpu_used + spill).min(gpu_limit),
            ..Default::default()
        }
    }
}

pub(super) fn known_request(flags: u32) -> bool {
    flags & !0x1f == 0x2000_0000 && flags & 0x1f != 0
}

static GENERAL: AtomicUsize = AtomicUsize::new(0);

pub(super) fn allocated(size: usize) {
    GENERAL.fetch_add(size, Relaxed);
}

pub(super) fn freed(size: usize) {
    GENERAL.fetch_sub(size, Relaxed);
}

struct Reservation {
    end: usize,
    band: Band,
    // Sorted, disjoint, and coalesced. The common case is a single range.
    committed: Vec<Range<usize>>,
}

impl Reservation {
    fn commit(&mut self, mut span: Range<usize>) {
        let first = self.committed.partition_point(|old| old.end < span.start);
        let after = self.committed.partition_point(|old| old.start <= span.end);
        if first < after {
            span.start = span.start.min(self.committed[first].start);
            span.end = span.end.max(self.committed[after - 1].end);
        }
        self.committed.splice(first..after, [span]);
    }

    fn decommit(&mut self, span: Range<usize>) {
        let first = self.committed.partition_point(|old| old.end <= span.start);
        let after = self.committed.partition_point(|old| old.start < span.end);
        if first < after {
            let left = self.committed[first].start..span.start;
            let right = span.end..self.committed[after - 1].end;
            self.committed.splice(
                first..after,
                [left, right].into_iter().filter(|r| !r.is_empty()),
            );
        }
    }
}

#[derive(Default)]
struct Virtual(BTreeMap<usize, Reservation>);

const HOST_PAGE: usize = 4096;

impl Virtual {
    fn allocate(&mut self, at: usize, end: usize, kind: u32, flags: u64) {
        if at == 0 || end <= at {
            return;
        }
        let end = end.next_multiple_of(HOST_PAGE);
        if kind & MEM_RESERVE != 0 {
            self.0.insert(
                at,
                Reservation {
                    end,
                    band: Band::from_flags(flags),
                    committed: Vec::new(),
                },
            );
        }
        if kind & MEM_COMMIT != 0
            && let Some((_, r)) = self.0.range_mut(..=at).next_back()
            && end <= r.end
        {
            r.commit(at..end);
        }
    }

    fn free(&mut self, at: usize, size: usize, kind: u32) {
        if kind & MEM_RELEASE != 0 && size == 0 {
            self.0.remove(&at);
        } else if kind & (MEM_DECOMMIT | MEM_RELEASE) != 0
            && let Some((&base, r)) = self.0.range_mut(..=at).next_back()
            && at < r.end
        {
            if size == 0 && base == at {
                r.committed.clear();
            } else if size != 0 {
                r.decommit((at & !(HOST_PAGE - 1))..(at + size).next_multiple_of(HOST_PAGE));
            }
        }
    }

    fn add_to(&self, usage: &mut Usage) {
        for r in self.0.values() {
            usage.add(r.band, r.committed.iter().map(|span| span.len()).sum());
        }
    }
}

static VIRTUAL: Mutex<Virtual> = Mutex::new(Virtual(BTreeMap::new()));

fn ledger() -> std::sync::MutexGuard<'static, Virtual> {
    VIRTUAL.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) fn placed(at: usize, requested: usize, size: usize, kind: u32, flags: u64) {
    if mode() != Mode::Legacy && at != 0 {
        let (start, kind) = if requested == 0 {
            (at, kind | MEM_RESERVE)
        } else {
            (requested, kind)
        };
        ledger().allocate(at, start + size, kind, flags);
    }
}

pub(super) fn snapshot(flags: u32, gpu: usize, standard: usize) -> WorkingSet {
    let (mut usage, pages) = {
        let physical = super::physical();
        (physical.usage, physical.pages.len())
    };
    ledger().add_to(&mut usage);
    usage.add(Band::PreferStandard, GENERAL.load(Relaxed));
    usage.report(flags, gpu, standard, pages)
}

/// A title might import the query without ever asking. Avoid waiting on
/// any thread that could already be suspended during shutdown.
pub(super) fn report_shadow() {
    let (gpu, standard) = larp_gpu::console::current().title_memory();
    let standard = standard.saturating_sub(super::TRANSFERRED.load(Relaxed));
    let Ok(p) = super::PHYSICAL.try_lock() else {
        return;
    };
    let (mut usage, pages) = (p.usage, p.pages.len());
    drop(p);
    let Ok(vm) = VIRTUAL.try_lock() else { return };
    vm.add_to(&mut usage);
    drop(vm);
    usage.add(Band::PreferStandard, GENERAL.load(Relaxed));
    let guest = usage.report(0x2000_0001, gpu, standard, pages);
    let host = super::legacy_stats(gpu, standard);
    tracing::info!(
        ?guest,
        host_commit = host.title_used,
        "title memory: shadow at exit"
    );
}

// A title can return an XMem reservation through the Win32 import, or
// commit a part of it through VirtualAlloc. Observe only resolved guest
// imports, never the runtime's own VirtualAlloc / VirtualFree calls.
pub(crate) fn vm_override(dll: &str, symbol: &larp_pe::ImportSymbol) -> Option<usize> {
    let larp_pe::ImportSymbol::Name { name, .. } = symbol else {
        return None;
    };
    let target = match name.as_str() {
        "VirtualFree" => release as *const () as usize,
        "VirtualAlloc" => allocate as *const () as usize,
        _ => return None,
    };
    let dll = dll.to_ascii_lowercase();
    (mode() != Mode::Legacy
        && (matches!(dll.as_str(), "kernel32.dll" | "kernelbase.dll")
            || dll.starts_with("api-ms-win-core-memory-")))
    .then_some(target)
}

unsafe extern "system" fn allocate(
    base: *const c_void,
    size: usize,
    kind: u32,
    protect: u32,
) -> *mut c_void {
    // SAFETY: the unmodified host call validates the guest's range.
    let at = unsafe { VirtualAlloc(base, size, kind, protect) };
    if !at.is_null() && kind & (MEM_RESERVE | MEM_COMMIT) != 0 {
        let error = unsafe { GetLastError() };
        placed(at as usize, base as usize, size, kind, 0);
        unsafe { SetLastError(error) };
    }
    at
}

pub(super) unsafe extern "system" fn release(base: *mut c_void, size: usize, kind: u32) -> i32 {
    // Order removal before a concurrent reservation of the same address.
    let mut vm = ledger();
    // SAFETY: identical arguments to the original guest import.
    let ok = unsafe { VirtualFree(base, size, kind) };
    let error = unsafe { GetLastError() };
    if ok != 0 {
        vm.free(base as usize, size, kind);
    }
    drop(vm);
    unsafe { SetLastError(error) };
    ok
}
