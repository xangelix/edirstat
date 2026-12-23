use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering},
    },
    time::Instant,
};

use arc_swap::{ArcSwap, ArcSwapOption};
use compact_str::CompactString;

use crate::arena::{FileArenaSnapshot, NodeStorage, StringPool};

/// Live counters describing scan progress, shared between the traversal engine
/// and any frontends displaying them.
#[derive(Debug, Clone, Default)]
pub struct TraversalStats {
    pub files_scanned: Arc<AtomicUsize>,
    pub dirs_scanned: Arc<AtomicUsize>,
    /// 64 bits everywhere: a `usize` is 32 in the browser, and wraps at 4 GiB.
    pub bytes_scanned: Arc<AtomicU64>,
}

impl TraversalStats {
    pub fn reset(&self) {
        self.files_scanned.store(0, Ordering::SeqCst);
        self.dirs_scanned.store(0, Ordering::SeqCst);
        self.bytes_scanned.store(0, Ordering::SeqCst);
    }
}

#[derive(Debug)]
pub struct SharedState {
    /// Atomic pointer to the latest immutable snapshot of the tree
    pub current_snapshot: ArcSwap<FileArenaSnapshot>,
    /// Indicates whether the scanner is actively running
    pub is_scanning: Arc<AtomicBool>,
    /// When the last scan ended
    pub scan_finished: ArcSwapOption<Instant>,
    /// Indicates whether a cancellation request has been triggered
    pub scan_cancel: Arc<AtomicBool>,
    /// Background-computed live extension statistics (ext, `total_size`, `file_count`)
    pub extension_stats: ArcSwap<Vec<(CompactString, u64, u32)>>,
    /// Live scan progress counters (files/dirs/bytes scanned)
    pub scan_stats: TraversalStats,
}

impl Default for SharedState {
    fn default() -> Self {
        Self::new()
    }
}

impl SharedState {
    #[must_use]
    pub fn new() -> Self {
        let initial_snapshot = FileArenaSnapshot {
            nodes: Arc::new(NodeStorage::Owned(Vec::new())),
            string_pool: Arc::new(StringPool::new()),
            dir_counts: Arc::new(Vec::new()),
            extensions: crate::extensions::ExtensionStore::default(),
        };
        Self {
            current_snapshot: ArcSwap::new(Arc::new(initial_snapshot)),
            is_scanning: Arc::new(AtomicBool::new(false)),
            scan_finished: ArcSwapOption::empty(),
            scan_cancel: Arc::new(AtomicBool::new(false)),
            extension_stats: ArcSwap::new(Arc::new(Vec::new())),
            scan_stats: TraversalStats::default(),
        }
    }

    /// Marks the running scan as ended, and when.
    pub fn finish_scan(&self) {
        self.scan_finished.store(Some(Arc::new(Instant::now())));
        self.is_scanning.store(false, Ordering::SeqCst);
    }

    /// Publish a new immutable snapshot atomically.
    pub fn store_snapshot(&self, snapshot: FileArenaSnapshot) {
        self.current_snapshot.store(Arc::new(snapshot));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::arena::{FileNode, StringId};

    #[test]
    fn test_traversal_stats_default_zeroed() {
        let stats = TraversalStats::default();
        assert_eq!(stats.files_scanned.load(Ordering::SeqCst), 0);
        assert_eq!(stats.dirs_scanned.load(Ordering::SeqCst), 0);
        assert_eq!(stats.bytes_scanned.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn a_finished_scan_says_when_it_ended() {
        let state = SharedState::new();
        assert!(state.scan_finished.load().is_none());
        let start = Instant::now();
        state.is_scanning.store(true, Ordering::SeqCst);
        state.finish_scan();
        assert!(!state.is_scanning.load(Ordering::SeqCst));
        let finished = state.scan_finished.load_full();
        assert!(finished.is_some_and(|at| *at >= start && *at <= Instant::now()));
    }

    #[test]
    fn test_traversal_stats_clone_shares_counters() {
        let stats = TraversalStats::default();
        let clone = stats.clone();

        stats.files_scanned.fetch_add(7, Ordering::SeqCst);
        clone.dirs_scanned.fetch_add(3, Ordering::SeqCst);
        stats.bytes_scanned.fetch_add(1024, Ordering::SeqCst);

        assert_eq!(clone.files_scanned.load(Ordering::SeqCst), 7);
        assert_eq!(stats.dirs_scanned.load(Ordering::SeqCst), 3);
        assert_eq!(clone.bytes_scanned.load(Ordering::SeqCst), 1024);
    }

    #[test]
    fn test_traversal_stats_reset_zeroes_counters() {
        let stats = TraversalStats::default();
        stats.files_scanned.fetch_add(5, Ordering::SeqCst);
        stats.dirs_scanned.fetch_add(2, Ordering::SeqCst);
        stats.bytes_scanned.fetch_add(4096, Ordering::SeqCst);

        stats.reset();

        assert_eq!(stats.files_scanned.load(Ordering::SeqCst), 0);
        assert_eq!(stats.dirs_scanned.load(Ordering::SeqCst), 0);
        assert_eq!(stats.bytes_scanned.load(Ordering::SeqCst), 0);
    }

    #[test]
    fn test_shared_state_new_is_empty() {
        let state = SharedState::new();
        assert_eq!(state.current_snapshot.load().nodes.len(), 0);
        assert!(!state.is_scanning.load(Ordering::SeqCst));
        assert!(!state.scan_cancel.load(Ordering::SeqCst));
        assert!(state.extension_stats.load().is_empty());
    }

    #[test]
    fn test_shared_state_store_snapshot_swaps() {
        let state = SharedState::new();
        let before = state.current_snapshot.load();
        assert_eq!(before.nodes.len(), 0);

        let snapshot = FileArenaSnapshot {
            nodes: Arc::new(NodeStorage::Owned(vec![FileNode::new(
                StringId(0),
                None,
                true,
                false,
                0,
                0,
            )])),
            string_pool: Arc::new(StringPool::new()),
            dir_counts: Arc::new(vec![0]),
            extensions: crate::extensions::ExtensionStore::default(),
        };
        state.store_snapshot(snapshot);

        let after = state.current_snapshot.load();
        assert_eq!(after.nodes.len(), 1);
        // Arc-swap semantics: a guard loaded before the store still sees the old snapshot.
        assert_eq!(before.nodes.len(), 0);
    }
}
