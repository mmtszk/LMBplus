//! Bounded diagnostic census of the guest ABI. Count calls, including ones
//! that fail validation, before interpreting their arguments.
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Clone, Copy, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Query {
    Suggest(u32, Option<(u32, u32, u32)>),
    Create(Option<(u32, u32, u32)>),
    WorkingSet(u32),
    Physical(u64),
    Virtual(u32, u64),
    Transfer(u32),
}

#[derive(Default)]
struct Census {
    counts: BTreeMap<Query, u64>,
    other: u64,
}

impl Census {
    const LIMIT: usize = 256;

    fn add(&mut self, q: Query) {
        if self.counts.len() < Self::LIMIT || self.counts.contains_key(&q) {
            *self.counts.entry(q).or_default() += 1;
        } else {
            self.other += 1;
        }
    }
}

static CENSUS: Mutex<Census> = Mutex::new(Census {
    counts: BTreeMap::new(),
    other: 0,
});

pub(super) fn count(q: Query) {
    CENSUS.lock().unwrap_or_else(|e| e.into_inner()).add(q);
}

pub(super) fn report() {
    let c = CENSUS.lock().unwrap_or_else(|e| e.into_inner());
    tracing::info!(
        counts = ?c.counts,
        other = c.other,
        "guest queries (XG dimension, layout, resource flags)"
    );
}

#[test]
fn census_stays_bounded_and_keeps_counting_known_queries() {
    let mut c = Census::default();
    for i in 0..=Census::LIMIT {
        c.add(Query::Physical(i as u64));
    }
    c.add(Query::Physical(0));
    assert_eq!(c.counts.len(), Census::LIMIT);
    assert_eq!(c.counts[&Query::Physical(0)], 2);
    assert_eq!(c.other, 1);
}
