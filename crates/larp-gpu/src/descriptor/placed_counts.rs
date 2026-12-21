//! Inspect the original placed-view words before normalization. The UAV
//! counter address (not the offset into it) indicates a counter resource.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

static SRVS: AtomicU64 = AtomicU64::new(0);
static UAVS: AtomicU64 = AtomicU64::new(0);
static BUFFERS: AtomicU64 = AtomicU64::new(0);
static COUNTERS: AtomicU64 = AtomicU64::new(0);
static OFFSETS: AtomicU64 = AtomicU64::new(0);
static SRV_EXTRAS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];

fn buffer_counter(d: &[u32; 16]) -> (bool, bool) {
    (d[12] | d[13] != 0, d[6] | d[7] != 0)
}

pub(super) fn uav(d: &[u32; 16]) {
    UAVS.fetch_add(1, Relaxed);
    if d[1] == 1 {
        BUFFERS.fetch_add(1, Relaxed);
        let (counter, offset) = buffer_counter(d);
        if counter {
            COUNTERS.fetch_add(1, Relaxed);
        }
        if offset {
            OFFSETS.fetch_add(1, Relaxed);
        }
    }
}

pub(super) fn srv(d: &[u32; 16]) {
    SRVS.fetch_add(1, Relaxed);
    for (count, &word) in SRV_EXTRAS.iter().zip(&d[12..]) {
        if word != 0 {
            count.fetch_add(1, Relaxed);
        }
    }
}

pub(super) fn report() {
    tracing::info!(
        srvs = SRVS.load(Relaxed),
        srv_tail_nonzero = ?SRV_EXTRAS.each_ref().map(|n| n.load(Relaxed)),
        uavs = UAVS.load(Relaxed),
        buffer_uavs = BUFFERS.load(Relaxed),
        counters = COUNTERS.load(Relaxed),
        nonzero_offsets = OFFSETS.load(Relaxed),
        "placed view inputs"
    );
}

#[test]
fn counter_address_and_byte_offset_are_independent_64_bit_fields() {
    let mut d = [0; 16];
    d[1] = 1;
    d[10] = 4096;
    d[14] = 1;
    assert_eq!(buffer_counter(&d), (false, false));
    d[13] = 2;
    assert_eq!(buffer_counter(&d), (true, false));
    d[13] = 0;
    d[7] = 1;
    assert_eq!(buffer_counter(&d), (false, true));
    d[12] = 4096;
    assert_eq!(buffer_counter(&d), (true, true));
}
