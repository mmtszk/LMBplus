use super::*;
use crate::modules::xmem::{
    ALLOC_32BIT, MIB, PAGES_64K, XMemAllocDefault, XMemAllocatePhysicalPages, XMemFreeDefault,
    XMemFreePhysicalPages, XMemGetWorkingSetStatistics, XMemMapPhysicalPages, XMemTransferMemory,
    XMemVirtualAlloc, alias_pool_pages, physical,
};
use std::ptr::{null, null_mut};
use windows_sys::Win32::System::Memory::{PAGE_NOACCESS, PAGE_READWRITE};

const TITLE: u32 = 0x2000_0001;

#[test]
fn committed_spans_coalesce_and_decommit_splits_without_double_charging() {
    let mut vm = Virtual::default();
    let base = 2 * PAGE;
    let used = |v: &Virtual| {
        let mut usage = Usage::default();
        v.add_to(&mut usage);
        usage.report(TITLE, MIB, MIB, 0).title_used
    };
    vm.allocate(base, base + 5 * PAGE, MEM_RESERVE, 0x283);
    vm.allocate(0, PAGE, MEM_RESERVE | MEM_COMMIT, 0);
    assert_eq!(used(&vm), 0);
    for (a, b) in [(2, 4), (0, 1), (1, 3), (0, 4), (3, 5)] {
        vm.allocate(base + a * PAGE, base + b * PAGE, MEM_COMMIT, 0);
    }
    assert_eq!(used(&vm), 5 * PAGE);
    vm.free(base + PAGE, 2 * PAGE, MEM_DECOMMIT);
    vm.free(base + PAGE, 2 * PAGE, MEM_DECOMMIT);
    assert_eq!(used(&vm), 3 * PAGE);
    vm.free(base + 3, 1, MEM_DECOMMIT);
    assert_eq!(used(&vm), 3 * PAGE - HOST_PAGE);
    vm.free(base, 0, MEM_DECOMMIT);
    assert_eq!(used(&vm), 0);
    vm.allocate(base, base + PAGE, MEM_COMMIT, 0);
    assert_eq!(used(&vm), PAGE);
    vm.free(base, 0, MEM_RELEASE);
    assert!(vm.0.is_empty());
}

#[test]
fn flags_and_bandwidth_are_independent_of_host_memory() {
    for mask in 1..=31 {
        assert!(known_request(0x2000_0000 | mask));
    }
    for bad in [0, 1, 0x2000_0000, 0x2000_0021, 0x4000_0001] {
        assert!(!known_request(bad));
    }
    let mut usage = Usage::default();
    for (flags, bytes) in [(0x83, 2), (0x183, 3), (0x283, 4), (0x383, 1), (0x293, 5)] {
        usage.add(Band::from_flags(flags), bytes * PAGE);
    }
    let stats = usage.report(TITLE | 30, 8 * PAGE, 3 * PAGE, 10);
    assert_eq!(
        (stats.title_used, stats.gpu_optimal_used),
        (10 * PAGE, 7 * PAGE)
    );
    assert_eq!((stats.physical_pages, stats.tools_used), (10, 0));
    assert_eq!(usage.report(TITLE, 0, 100 * PAGE, 10).gpu_optimal_used, 0);
    let other = usage.report(0x2000_001e, MIB, MIB, 10);
    assert_eq!(
        (other.title_limit, other.title_used, other.physical_pages),
        (0, 0, 0)
    );
    let mut prefer = Usage::default();
    prefer.add(Band::PreferGpu, 4 * PAGE);
    assert_eq!(
        prefer.report(TITLE, PAGE, 4 * PAGE, 0).gpu_optimal_used,
        PAGE
    );
}

#[test]
fn import_tracking_is_limited_to_the_guest_memory_api() {
    use larp_pe::ImportSymbol;
    let named = |s: &str| ImportSymbol::Name {
        hint: 0,
        name: s.to_owned(),
    };
    assert!(vm_override("other.dll", &named("VirtualFree")).is_none());
    assert!(vm_override("kernel32.dll", &named("VirtualProtect")).is_none());
    assert!(vm_override("kernel32.dll", &ImportSymbol::Ordinal(1)).is_none());
    if mode() != Mode::Legacy {
        assert!(vm_override("api-ms-win-core-memory-l1-1-0.dll", &named("VirtualFree")).is_some());
        assert!(vm_override("KERNEL32.DLL", &named("VirtualAlloc")).is_some());
    }
}

fn sample(flags: u32) -> WorkingSet {
    #[repr(C)]
    struct Guarded {
        before: u64,
        stats: WorkingSet,
        after: [u8; 48],
    }
    let mut g = Guarded {
        before: 31,
        stats: WorkingSet::default(),
        after: [0xcc; 48],
    };
    assert_ne!(XMemGetWorkingSetStatistics(flags, &mut g.stats), 0);
    assert_eq!(g.before, 31);
    assert_eq!(g.after, [0xcc; 48]);
    g.stats
}

#[test]
fn guest_accounting_handles_host_allocations_aliases_and_partial_free() {
    // The exported API, alias pool size and transfers are process-global.
    // Isolate this exercise from the other allocator and mapped-view tests.
    const CHILD: &str = "LARP_TEST_XMEM_GUEST_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let test = std::thread::current();
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test.name().unwrap(), "--nocapture"])
            .env(CHILD, "1")
            .env("LARP_XMEM_STATS", "guest")
            .status()
            .unwrap();
        assert!(status.success());
        return;
    }
    let initial = sample(TITLE);
    assert_eq!(initial.title_used, 0);
    assert_eq!(XMemGetWorkingSetStatistics(TITLE, null_mut()), 0);
    let host = vec![1u8; 64 * MIB];
    assert_eq!(sample(TITLE).title_used, 0);
    std::hint::black_box(&host);
    drop(host);
    assert!(XMemAllocDefault(usize::MAX, 0).is_null());
    let heap = XMemAllocDefault(1234, 0);
    assert!(!heap.is_null());
    assert_eq!(sample(TITLE).title_used, 1234);
    XMemFreeDefault(heap, 0);
    let low = XMemAllocDefault(PAGE, ALLOC_32BIT);
    if !low.is_null() {
        assert_eq!(sample(TITLE).title_used, PAGE);
        XMemFreeDefault(low, ALLOC_32BIT);
    }
    let at = XMemVirtualAlloc(null_mut(), 3 * PAGE, MEM_RESERVE, 0x283, PAGE_READWRITE);
    assert!(!at.is_null());
    assert_eq!(sample(TITLE).title_used, 0);
    for _ in 0..2 {
        assert_eq!(
            unsafe { allocate(at, 2 * PAGE, MEM_COMMIT, PAGE_READWRITE) },
            at
        );
    }
    assert_eq!(sample(TITLE).gpu_optimal_used, 2 * PAGE);
    assert_eq!(unsafe { release(at, PAGE, MEM_RELEASE) }, 0);
    assert_eq!(sample(TITLE).title_used, 2 * PAGE);
    assert_ne!(unsafe { release(at, PAGE, MEM_DECOMMIT) }, 0);
    assert_eq!(sample(TITLE).title_used, PAGE);
    assert_ne!(unsafe { release(at, 0, MEM_RELEASE) }, 0);
    assert_eq!(sample(TITLE).title_used, 0);

    let mut numbers = [0usize; 16];
    let mut n = 0;
    assert_eq!(
        XMemAllocatePhysicalPages(0, &mut n, numbers.as_mut_ptr()),
        0
    );
    assert_eq!(sample(TITLE).physical_pages, 0);
    n = numbers.len();
    alias_pool_pages(n);
    assert_ne!(
        XMemAllocatePhysicalPages(0x280, &mut n, numbers.as_mut_ptr()),
        0
    );
    assert_eq!(n, 16);
    assert!(physical().pages[&numbers[0]].section.5);
    let both = sample(TITLE | 2);
    assert_eq!(
        (both.physical_pages, both.title_used, both.gpu_optimal_used),
        (16, MIB, MIB)
    );
    assert_eq!(sample(0x2000_0002).physical_pages, 0);
    let reserve = || {
        XMemVirtualAlloc(
            null_mut(),
            PAGE,
            MEM_RESERVE | PAGES_64K,
            0x21,
            PAGE_NOACCESS,
        )
    };
    let (a, b) = (reserve(), reserve());
    assert!(!a.is_null() && !b.is_null());
    for (first, second) in [(b, a), (a, b)] {
        for at in [first, second] {
            assert_eq!(XMemMapPhysicalPages(at, 1, numbers.as_ptr()), at);
        }
        assert_eq!(sample(TITLE).title_used, MIB);
        for at in [second, first] {
            assert_eq!(XMemMapPhysicalPages(at, 1, null()), at);
        }
        assert_eq!(sample(TITLE).physical_pages, 16);
    }
    for at in [a, b] {
        assert_ne!(unsafe { release(at, 0, MEM_RELEASE) }, 0);
    }
    assert_ne!(XMemFreePhysicalPages(5, numbers.as_ptr()), 0);
    assert_eq!(XMemFreePhysicalPages(1, numbers.as_ptr()), 0);
    assert_eq!(sample(TITLE).physical_pages, 11);
    assert_eq!(sample(TITLE).title_used, 11 * PAGE);
    assert_ne!(XMemFreePhysicalPages(11, numbers[5..].as_ptr()), 0);
    assert_eq!(sample(TITLE).title_used, 0);
    check_cluster_accounting();
    assert_eq!(XMemTransferMemory(0, usize::MAX), 0);
    assert_eq!(XMemTransferMemory(1, 1), 0);
    assert_eq!(sample(TITLE).title_limit, initial.title_limit);
    assert_ne!(XMemTransferMemory(0, 1), 0);
    assert_eq!(sample(TITLE).title_limit, initial.title_limit - 2 * MIB);
    assert_eq!(sample(TITLE).gpu_optimal_limit, initial.gpu_optimal_limit);
}

// Runs in the same isolated child, after a non-clustered 16-page section.
fn check_cluster_accounting() {
    const CLUSTER: u64 = 0x2000_0000;
    let mut pages = [usize::MAX; 64];
    let mut n = 31;
    assert_eq!(
        XMemAllocatePhysicalPages(CLUSTER, &mut n, pages.as_mut_ptr()),
        0
    );
    // SAFETY: this reads the current thread's error value.
    let error = unsafe { windows_sys::Win32::Foundation::GetLastError() };
    assert_eq!(error, windows_sys::Win32::Foundation::ERROR_INVALID_PARAMETER);
    assert_eq!(n, 0);
    assert_eq!(pages, [usize::MAX; 64]);
    assert_eq!(sample(TITLE).physical_pages, 0);
    assert_eq!(sample(TITLE).title_used, 0);

    n = pages.len();
    assert_ne!(
        XMemAllocatePhysicalPages(CLUSTER | 0x280, &mut n, pages.as_mut_ptr()),
        0
    );
    assert_eq!(n, pages.len());
    for block in pages.chunks_exact(32) {
        assert_eq!((block[0] << 12) % (2 * MIB), 0);
        assert!(block.windows(2).all(|p| p[1] - p[0] == PAGE >> 12));
    }
    let stats = sample(TITLE);
    assert_eq!((stats.physical_pages, stats.title_used), (64, 4 * MIB));
    assert_ne!(XMemFreePhysicalPages(32, pages[32..].as_ptr()), 0);
    assert_eq!(sample(TITLE).physical_pages, 32);
    assert_eq!(sample(TITLE).gpu_optimal_used, 2 * MIB);
    assert_ne!(XMemFreePhysicalPages(32, pages.as_ptr()), 0);
    assert_eq!(sample(TITLE).title_used, 0);
}
