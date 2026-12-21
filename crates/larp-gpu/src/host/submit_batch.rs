/// A texture barrier with SyncAfter = NONE forbids any later reference
/// to that subresource within ExecuteCommandLists. Guest recordings run
/// in parallel, so only submission order can establish this boundary.
/// Track whole resources conservatively, including descriptor-only uses.
#[derive(Default)]
pub(super) struct TextureScope {
    released: Vec<usize>,
}

impl TextureScope {
    pub(super) fn split_before(&mut self, names: impl FnMut(&usize) -> bool) -> bool {
        if self.released.iter().any(names) {
            self.clear();
            return true;
        }
        false
    }

    pub(super) fn note(&mut self, key: usize, sync_after: u32) {
        if sync_after == crate::barriers::SYNC_NONE {
            self.released.push(key);
        }
    }

    pub(super) fn clear(&mut self) {
        super::Reuse::reuse(&mut self.released);
    }
}

/// Append already-admitted DIRECT lists to the last prelude batch inside one
/// submission. Group ends are fence marks, including repeated marks for empty
/// groups, and stay at precisely the same command-list boundaries.
pub(super) fn prepend<T>(preludes: &mut Vec<T>, lists: &mut Vec<T>, ends: &mut [usize]) -> usize {
    let prefix = preludes.len();
    preludes.append(lists);
    for end in ends {
        *end += prefix;
    }
    prefix
}

#[cfg(test)]
mod tests {
    use super::{TextureScope, prepend};

    #[test]
    fn sync_none_only_splits_a_later_list_reusing_a_released_texture() {
        use crate::barriers::{SYNC_ALL, SYNC_NONE};
        let mut scope = TextureScope::default();
        scope.note(1, SYNC_ALL);
        scope.note(2, SYNC_NONE);
        scope.note(3, SYNC_NONE);
        assert!(!scope.split_before(|k| [1, 4].contains(k)));
        assert!(scope.split_before(|k| [1, 2].contains(k)));
        assert!(!scope.split_before(|&k| k == 3), "the split ended both lifetimes");
        scope.note(2, SYNC_NONE);
        scope.clear(); // existing bottom-of-pipe fence
        assert!(!scope.split_before(|&k| k == 2));
    }

    #[test]
    fn independent_preludes_join_the_first_group_without_reordering() {
        let mut preludes = vec!["object", "mip", "texture"];
        let mut lists = vec!["title 0", "title 1", "readback"];
        let mut ends = [];
        assert_eq!(prepend(&mut preludes, &mut lists, &mut ends), 3);
        assert!(lists.is_empty());
        assert_eq!(
            preludes,
            ["object", "mip", "texture", "title 0", "title 1", "readback"]
        );
    }

    #[test]
    fn every_bottom_of_pipe_fence_still_follows_the_same_list() {
        let mut preludes = vec![1, 2];
        let mut lists = vec![3, 4, 5, 6];
        let mut ends = [0, 2, 2, 3];
        prepend(&mut preludes, &mut lists, &mut ends);
        assert_eq!(ends, [2, 4, 4, 5]);
        let mut start = 0;
        let groups = ends
            .into_iter()
            .chain([preludes.len()])
            .map(|end| {
                let batch = &preludes[start..end];
                start = end;
                batch
            })
            .collect::<Vec<_>>();
        assert_eq!(groups, [&[1, 2][..], &[3, 4], &[], &[5], &[6]]);
    }
}
