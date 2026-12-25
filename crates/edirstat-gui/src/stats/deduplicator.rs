#[cfg(not(target_family = "wasm"))]
use std::{
    collections::HashMap,
    fs::File,
    io::{Read, Seek, SeekFrom},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

use prettier_bytes::ByteFormatter;

use fluent_zero::t;
#[cfg(not(target_family = "wasm"))]
use rayon::iter::{IntoParallelIterator as _, ParallelIterator as _};

pub const HASH_BLOCK_SIZE: usize = 4096; // 4KB hashing block size
pub const MULTI_RANGE_SPREAD_SIZE: u64 = 100 * 1024 * 1024; // 100MB spread size for multi-range checks

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashResult {
    Success([u8; 32]),
    Skipped,
    Error,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DuplicateGroup {
    pub size: u64,
    pub nodes: Vec<u32>,
    pub file_ids: Vec<(u64, u64)>,
}

impl DuplicateGroup {
    /// Bytes that keeping only one of the files would free. Hardlinks share one copy of the data.
    #[must_use]
    pub fn reclaimable(&self) -> u64 {
        let mut ids: Vec<(u64, u64)> = Vec::new();
        if self.file_ids.len() == self.nodes.len() {
            ids.extend(self.file_ids.iter().filter(|&&id| id != (0, 0)));
            ids.sort_unstable();
            ids.dedup();
        }
        let copies = if ids.is_empty() {
            self.nodes.len()
        } else {
            ids.len()
        };
        self.size * (copies as u64).saturating_sub(1)
    }
}

#[derive(Clone, Debug)]
pub struct DuplicateRow {
    pub node_idx: u32,
    pub group_idx: usize,
    pub filename: String,
    pub parent_path: String,
    pub size: u64,
    pub size_str: String,
    pub reclaimable_str: String,
    /// Raw Unix timestamp for the created time; formatted at render-time.
    pub created_timestamp: u32,
    /// Raw Unix timestamp for the modified time; formatted at render-time.
    pub modified_timestamp: u32,
    pub is_original: bool,
    pub is_hardlink: bool,
}

#[derive(Clone, Debug, Default)]
pub struct DeduplicationResults {
    pub groups: Vec<DuplicateGroup>,
    pub flat_rows: Vec<DuplicateRow>,
    /// How long the search took, once it has finished.
    pub finished_in: Option<std::time::Duration>,
}

impl DeduplicationResults {
    /// Drops files that are gone, and the groups they leave with a single file.
    pub fn remove_nodes(
        &mut self,
        gone: &std::collections::HashSet<u32>,
        snapshot: &crate::arena::FileArenaSnapshot,
    ) {
        for group in &mut self.groups {
            let mut i = 0;
            while i < group.nodes.len() {
                if gone.contains(&group.nodes[i]) {
                    group.nodes.remove(i);
                    if i < group.file_ids.len() {
                        group.file_ids.remove(i);
                    }
                } else {
                    i += 1;
                }
            }
        }
        self.groups.retain(|group| group.nodes.len() >= 2);
        self.rebuild_flat_rows(snapshot);
    }

    /// What the finished search found, less what has been deleted or linked since.
    #[must_use]
    pub fn summary(&self) -> Option<String> {
        let duration = self.finished_in?;
        let reclaimable = self.groups.iter().map(DuplicateGroup::reclaimable).sum();
        let space = ByteFormatter::new().format(reclaimable).to_string();
        Some(
            t!("dedup-phase-finished", {
                "duration" => format!("{duration:.2?}"),
                "count" => self.groups.len(),
                "space" => space.as_str()
            })
            .into_owned(),
        )
    }

    pub fn rebuild_flat_rows(&mut self, snapshot: &crate::arena::FileArenaSnapshot) {
        let current_total_files: usize = self.groups.iter().map(|g| g.nodes.len()).sum();
        let mut flat_rows = Vec::with_capacity(current_total_files);

        for (g_idx, group) in self.groups.iter().enumerate() {
            let mut paired: Vec<(u32, (u64, u64))> = group
                .nodes
                .iter()
                .copied()
                .zip(group.file_ids.iter().copied())
                .collect();
            if paired.len() < group.nodes.len() {
                paired = group
                    .nodes
                    .iter()
                    .copied()
                    .map(|idx| (idx, (0, 0)))
                    .collect();
            }

            paired.sort_by(|a, b| {
                let node_a = &snapshot.nodes[a.0 as usize];
                let node_b = &snapshot.nodes[b.0 as usize];

                let mod_cmp = node_a.modified_timestamp.cmp(&node_b.modified_timestamp);
                if mod_cmp != std::cmp::Ordering::Equal {
                    return mod_cmp;
                }

                let cre_cmp = node_a.created_timestamp.cmp(&node_b.created_timestamp);
                if cre_cmp != std::cmp::Ordering::Equal {
                    return cre_cmp;
                }

                let name_a = snapshot.string_pool.get(node_a.name_id).unwrap_or("");
                let name_b = snapshot.string_pool.get(node_b.name_id).unwrap_or("");
                name_a.len().cmp(&name_b.len())
            });

            let total_reclaimable = group.reclaimable();

            for (f_idx, &(node_idx, file_id)) in paired.iter().enumerate() {
                let full_path = snapshot.get_full_path(node_idx);
                let path = std::path::Path::new(&full_path);

                let filename = path
                    .file_name()
                    .map_or_else(String::new, |s| s.to_string_lossy().into_owned());

                let parent_path = crate::arena::clean_unc_path(
                    &path
                        .parent()
                        .map_or_else(String::new, |s| s.to_string_lossy().into_owned()),
                )
                .into_owned();

                let node = &snapshot.nodes[node_idx as usize];

                let is_original = f_idx == 0;

                let is_hardlink = file_id != (0, 0)
                    && paired
                        .iter()
                        .any(|other| other.0 != node_idx && other.1 == file_id);

                let size_str = ByteFormatter::new().format(group.size).to_string();

                let reclaimable_str = if is_original {
                    ByteFormatter::new().format(total_reclaimable).to_string()
                } else {
                    let individual_reclaimable = if is_hardlink { 0 } else { group.size };
                    ByteFormatter::new()
                        .format(individual_reclaimable)
                        .to_string()
                };

                flat_rows.push(DuplicateRow {
                    node_idx,
                    group_idx: g_idx,
                    filename,
                    parent_path,
                    size: group.size,
                    size_str,
                    reclaimable_str,
                    // Store raw timestamps; the UI formats these at render-time.
                    created_timestamp: node.created_timestamp,
                    modified_timestamp: node.modified_timestamp,
                    is_original,
                    is_hardlink,
                });
            }
        }
        self.flat_rows = flat_rows;
    }

    /// Bytes that removing the selected duplicates would actually free. Hardlinks
    /// share one copy of the data, so an inode only counts once every one of its
    /// links in the group is selected; files without a known identity count singly.
    pub fn reclaimable_for(&self, is_selected: impl Fn(u32) -> bool) -> u64 {
        let mut links: Vec<((u64, u64), bool)> = Vec::new();
        self.groups
            .iter()
            .map(|group| {
                let ids_known = group.file_ids.len() == group.nodes.len();
                let mut freed_files = 0u64;
                links.clear();
                for (i, &node_idx) in group.nodes.iter().enumerate() {
                    let selected = is_selected(node_idx);
                    let id = if ids_known { group.file_ids[i] } else { (0, 0) };
                    if id == (0, 0) {
                        freed_files += u64::from(selected);
                    } else {
                        links.push((id, selected));
                    }
                }
                links.sort_unstable_by_key(|&(id, _)| id);
                let freed_inodes = links
                    .chunk_by(|a, b| a.0 == b.0)
                    .filter(|inode| inode.iter().all(|&(_, selected)| selected))
                    .count() as u64;
                group.size * (freed_files + freed_inodes)
            })
            .sum()
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DeduplicatorConfig {
    pub min_size: u64,
    pub ignore_system: bool,
    pub ignore_hidden: bool,
}

impl Default for DeduplicatorConfig {
    fn default() -> Self {
        Self {
            min_size: 1024, // 1 KB default
            ignore_system: true,
            ignore_hidden: true,
        }
    }
}

/// Helper function to check if a path is a system file or hidden
#[must_use]
pub fn is_excluded_path(path: &str, ignore_system: bool, ignore_hidden: bool) -> bool {
    if ignore_system {
        // Predefined lowercase segments to avoid runtime conversion allocations
        let system_patterns = [
            "system volume information",
            "$recycle.bin",
            "windows/system32",
            "/etc/",
            "/var/",
            "/usr/",
            "/proc/",
            "/sys/",
            "/dev/",
            "swapfile",
            "pagefile.sys",
        ];

        for pattern in &system_patterns {
            if crate::arena::contains_case_insensitive(path, pattern) {
                return true;
            }
        }
    }

    if ignore_hidden {
        // Hidden file/dir check: segments starting with a dot
        for segment in path.split(['/', '\\']) {
            if segment.starts_with('.') && segment != "." && segment != ".." {
                return true;
            }
        }
    }

    false
}

/// Hashing a range of a file
#[cfg(not(target_family = "wasm"))]
fn calculate_hash_at_range(
    path: &str,
    start_offset: u64,
    len: usize,
    expected_modified: u32,
    expected_created: u32,
) -> Option<[u8; 32]> {
    // 1. Verify metadata timestamps before reading.
    // Timestamps are stored as u32 epoch seconds, so compare the lower 32 bits.
    let metadata = std::fs::metadata(path).ok()?;

    if !metadata.is_file() || edirstat_core::fs_utils::is_dataless_file(&metadata) {
        return None; // non-regular file or dataless/cloud placeholder: do not read/hydrate
    }

    if let Ok(modified_time) = metadata.modified()
        && let Ok(duration) = modified_time.duration_since(std::time::UNIX_EPOCH)
        && duration.as_secs() as u32 != expected_modified
    {
        return None; // modified since snapshot
    }

    if let Ok(created_time) = metadata.created()
        && let Ok(duration) = created_time.duration_since(std::time::UNIX_EPOCH)
        && duration.as_secs() as u32 != expected_created
    {
        return None; // created since snapshot
    }

    let mut file = File::open(path).ok()?;
    file.seek(SeekFrom::Start(start_offset)).ok()?;

    let mut buffer = [0u8; HASH_BLOCK_SIZE];
    let read_len = len.min(HASH_BLOCK_SIZE);
    let n = file.read(&mut buffer[..read_len]).ok()?;

    let hash = blake3::hash(&buffer[..n]);
    Some(hash.into())
}

/// Multi-range hashing spread across large files (every 100MB)
#[cfg(not(target_family = "wasm"))]
fn calculate_multi_range_hash(
    path: &str,
    file_size: u64,
    expected_modified: u32,
    expected_created: u32,
) -> Option<[u8; 32]> {
    let metadata = std::fs::metadata(path).ok()?;

    if !metadata.is_file() || edirstat_core::fs_utils::is_dataless_file(&metadata) {
        return None; // non-regular file or dataless/cloud placeholder: do not read/hydrate
    }

    if let Ok(modified_time) = metadata.modified()
        && let Ok(duration) = modified_time.duration_since(std::time::UNIX_EPOCH)
        && duration.as_secs() as u32 != expected_modified
    {
        return None;
    }

    if let Ok(created_time) = metadata.created()
        && let Ok(duration) = created_time.duration_since(std::time::UNIX_EPOCH)
        && duration.as_secs() as u32 != expected_created
    {
        return None;
    }

    let mut file = File::open(path).ok()?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = vec![0u8; HASH_BLOCK_SIZE];

    let mut offset = MULTI_RANGE_SPREAD_SIZE;
    while offset + HASH_BLOCK_SIZE as u64 <= file_size {
        file.seek(SeekFrom::Start(offset)).ok()?;
        let n = file.read(&mut buffer).ok()?;
        hasher.update(&buffer[..n]);
        offset += MULTI_RANGE_SPREAD_SIZE;
    }

    Some(hasher.finalize().into())
}

/// Full cryptographic hash of the entire file contents
#[cfg(not(target_family = "wasm"))]
fn calculate_full_hash(
    path: &str,
    expected_modified: u32,
    expected_created: u32,
) -> Option<[u8; 32]> {
    let metadata = std::fs::metadata(path).ok()?;

    if !metadata.is_file() || edirstat_core::fs_utils::is_dataless_file(&metadata) {
        return None; // non-regular file or dataless/cloud placeholder: do not read/hydrate
    }

    if let Ok(modified_time) = metadata.modified()
        && let Ok(duration) = modified_time.duration_since(std::time::UNIX_EPOCH)
        && duration.as_secs() as u32 != expected_modified
    {
        return None;
    }

    if let Ok(created_time) = metadata.created()
        && let Ok(duration) = created_time.duration_since(std::time::UNIX_EPOCH)
        && duration.as_secs() as u32 != expected_created
    {
        return None;
    }

    let mut file = File::open(path).ok()?;
    let mut hasher = blake3::Hasher::new();
    let mut buffer = [0u8; 16384]; // 16KB stack buffer

    loop {
        let n = file.read(&mut buffer).ok()?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
    }

    Some(hasher.finalize().into())
}

pub type HashFn = dyn Fn(&str, u64, u32, u32) -> HashResult + Send + Sync;

/// Main execution routine of the background deduplication runner
#[allow(clippy::needless_pass_by_value)]
#[cfg(not(target_family = "wasm"))]
pub fn run_deduplication(
    snapshot: Arc<crate::arena::FileArenaSnapshot>,
    progress: atomic_progress::Progress,
    results: Arc<parking_lot::RwLock<DeduplicationResults>>,
    cancel: Arc<AtomicBool>,
    config: DeduplicatorConfig,
) {
    let start_time = Instant::now();
    let is_cancelled = || cancel.load(Ordering::SeqCst);
    let update_results = |groups: Vec<DuplicateGroup>| {
        let mut guard = results.write();
        guard.groups = groups;
        guard.rebuild_flat_rows(&snapshot);
    };

    let cancel_and_clear = || {
        progress.set_error(Some("Scan was cancelled."));
        progress.finish();
        *results.write() = DeduplicationResults::default();
    };

    if is_cancelled() {
        cancel_and_clear();
        return;
    }

    // Set state to SizeGrouping (Phase 1)
    progress.set_name(t!("dedup-phase1-size"));
    progress.set_total(0); // Indeterminate spinner initially
    progress.set_pos(0);

    // Initial rapid grouping purely by size
    let mut size_groups: HashMap<u64, Vec<u32>, ahash::RandomState> =
        HashMap::with_capacity_and_hasher(512, ahash::RandomState::new());

    for (idx, node) in snapshot.nodes.iter().enumerate() {
        if is_cancelled() {
            break;
        }

        if node.is_directory()
            || node.is_symlink()
            || node.is_special()
            || node.is_dataless()
            || node.has_no_permission()
        {
            continue;
        }

        // Copies have the same length, whatever space they take
        let size = node.size_by(crate::arena::SizeMetric::Logical);
        if size < config.min_size {
            continue;
        }

        size_groups.entry(size).or_default().push(idx as u32);
    }

    if is_cancelled() {
        cancel_and_clear();
        return;
    }

    // Identify candidate size groups containing duplicates
    let candidate_groups_count = size_groups
        .iter()
        .filter(|(_, nodes)| nodes.len() >= 2)
        .count();
    progress.set_name(t!("dedup-phase1-filter"));
    progress.set_total(candidate_groups_count as u64);
    progress.set_pos(0);

    let mut expected_timestamps = HashMap::with_capacity_and_hasher(
        (snapshot.nodes.len() / 10).max(16), // Heuristic estimate
        ahash::RandomState::new(),
    );
    let mut current_groups = Vec::new();
    let mut progress_counter = 0;

    // Filter candidate size groups through path exclusion checks
    for (size, nodes) in size_groups {
        if is_cancelled() {
            break;
        }

        if nodes.len() < 2 {
            continue;
        }

        progress_counter += 1;
        if progress_counter % 50 == 0 || progress_counter == candidate_groups_count {
            progress.set_pos(progress_counter as u64);
        }

        let mut filtered_nodes = Vec::new();
        for node_idx in nodes {
            let path = snapshot.get_full_path(node_idx);

            // Throttle UI update of processed files
            if node_idx % 100 == 0 {
                progress.set_item(path.clone());
            }

            if is_excluded_path(&path, config.ignore_system, config.ignore_hidden) {
                continue;
            }

            let node = &snapshot.nodes[node_idx as usize];
            expected_timestamps.insert(node_idx, (node.modified_timestamp, node.created_timestamp));
            filtered_nodes.push(node_idx);
        }

        if filtered_nodes.len() >= 2 {
            current_groups.push(DuplicateGroup {
                size,
                nodes: filtered_nodes,
                file_ids: Vec::new(),
            });
        }
    }

    if is_cancelled() {
        cancel_and_clear();
        return;
    }

    // Sort descending by size to process larger files first
    current_groups.sort_by_key(|g| std::cmp::Reverse(g.size));

    update_results(current_groups.clone());

    // Generic helper to process candidate groups during each hashing phase
    let run_hashing_phase = |current_groups: Vec<DuplicateGroup>,
                             hash_fn: &HashFn,
                             phase_name: &str|
     -> Option<Vec<DuplicateGroup>> {
        let total_groups = current_groups.len();
        progress.set_name(phase_name);
        progress.set_total(total_groups as u64);
        progress.set_pos(0);

        // Thread-safe atomic counter to track completed groups out-of-order
        let completed_groups = std::sync::atomic::AtomicUsize::new(0);

        // Process size blocks concurrently across all CPU cores
        let next_groups_res: Result<Vec<Vec<DuplicateGroup>>, ()> = current_groups
            .into_par_iter()
            .map(|group| {
                if cancel.load(Ordering::Relaxed) {
                    return Err(());
                }

                let mut local_groups = Vec::new();
                let mut hash_subgroups: HashMap<[u8; 32], Vec<u32>, ahash::RandomState> =
                    HashMap::with_capacity_and_hasher(8, ahash::RandomState::new());
                let mut failed_or_skipped = Vec::new();

                for &node_idx in &group.nodes {
                    // Micro-check cancellation inside file iterations for tight responsiveness
                    if cancel.load(Ordering::Relaxed) {
                        return Err(());
                    }

                    let path = snapshot.get_full_path(node_idx);

                    // Throttle progress text updates slightly to avoid atomic cache-line bouncing
                    if node_idx % 10 == 0 {
                        progress.set_item(path.clone()); // Show currently hashed file in real-time
                    }

                    let &(expected_mod, expected_cre) =
                        expected_timestamps.get(&node_idx).unwrap_or(&(0, 0));

                    match hash_fn(&path, group.size, expected_mod, expected_cre) {
                        HashResult::Success(hash) => {
                            hash_subgroups.entry(hash).or_default().push(node_idx);
                        }
                        HashResult::Skipped => {
                            failed_or_skipped.push(node_idx);
                        }
                        HashResult::Error => {
                            // Completely discard target nodes containing structural or reading errors
                        }
                    }
                }

                // Subgroups with duplicates
                for (_, nodes) in hash_subgroups {
                    if nodes.len() >= 2 {
                        local_groups.push(DuplicateGroup {
                            size: group.size,
                            nodes,
                            file_ids: Vec::new(),
                        });
                    }
                }

                // Too small files that were skipped are grouped back together
                if failed_or_skipped.len() >= 2 {
                    local_groups.push(DuplicateGroup {
                        size: group.size,
                        nodes: failed_or_skipped,
                        file_ids: Vec::new(),
                    });
                }

                // Increment progress position safely across worker threads
                let current_progress = completed_groups.fetch_add(1, Ordering::Relaxed);
                if current_progress.is_multiple_of(5) || current_progress + 1 == total_groups {
                    progress.set_pos(current_progress as u64 + 1);
                }

                Ok(local_groups)
            })
            .collect(); // Propagates a short-circuit Err if canceled mid-scan

        // Flatten the thread-isolated vector chunks back down into a single lineage line
        match next_groups_res {
            Ok(chunks) => Some(chunks.into_iter().flatten().collect()),
            Err(()) => None,
        }
    };

    // --- Phase 2: Prefix Hashing ---
    let prefix_hash_fn = |path: &str, _size: u64, expected_mod: u32, expected_cre: u32| {
        calculate_hash_at_range(path, 0, HASH_BLOCK_SIZE, expected_mod, expected_cre)
            .map_or(HashResult::Error, HashResult::Success)
    };
    let Some(groups) =
        run_hashing_phase(current_groups, &prefix_hash_fn, &t!("dedup-phase2-prefix"))
    else {
        cancel_and_clear();
        return;
    };
    current_groups = groups;
    current_groups.sort_by_key(|g| std::cmp::Reverse(g.size));
    update_results(current_groups.clone());

    // --- Phase 3: Midpoint Hashing ---
    let midpoint_hash_fn = |path: &str, size: u64, expected_mod: u32, expected_cre: u32| {
        if size <= (HASH_BLOCK_SIZE * 2) as u64 {
            return HashResult::Skipped;
        }
        let mid = size / 2;
        let start_offset = mid.saturating_sub(HASH_BLOCK_SIZE as u64 / 2);
        calculate_hash_at_range(
            path,
            start_offset,
            HASH_BLOCK_SIZE,
            expected_mod,
            expected_cre,
        )
        .map_or(HashResult::Error, HashResult::Success)
    };
    let Some(groups) = run_hashing_phase(
        current_groups,
        &midpoint_hash_fn,
        &t!("dedup-phase3-midpoint"),
    ) else {
        cancel_and_clear();
        return;
    };
    current_groups = groups;
    current_groups.sort_by_key(|g| std::cmp::Reverse(g.size));
    update_results(current_groups.clone());

    // --- Phase 4: Suffix Hashing ---
    let suffix_hash_fn = |path: &str, size: u64, expected_mod: u32, expected_cre: u32| {
        if size <= HASH_BLOCK_SIZE as u64 {
            return HashResult::Skipped;
        }
        let start_offset = size - HASH_BLOCK_SIZE as u64;
        calculate_hash_at_range(
            path,
            start_offset,
            HASH_BLOCK_SIZE,
            expected_mod,
            expected_cre,
        )
        .map_or(HashResult::Error, HashResult::Success)
    };
    let Some(groups) =
        run_hashing_phase(current_groups, &suffix_hash_fn, &t!("dedup-phase4-suffix"))
    else {
        cancel_and_clear();
        return;
    };
    current_groups = groups;
    current_groups.sort_by_key(|g| std::cmp::Reverse(g.size));
    update_results(current_groups.clone());

    // --- Phase 5: Multi-Range Hashing ---
    let multi_range_hash_fn = |path: &str, size: u64, expected_mod: u32, expected_cre: u32| {
        if size < MULTI_RANGE_SPREAD_SIZE {
            return HashResult::Skipped;
        }
        calculate_multi_range_hash(path, size, expected_mod, expected_cre)
            .map_or(HashResult::Error, HashResult::Success)
    };
    let Some(groups) = run_hashing_phase(
        current_groups,
        &multi_range_hash_fn,
        &t!("dedup-phase5-multirange"),
    ) else {
        cancel_and_clear();
        return;
    };
    current_groups = groups;
    current_groups.sort_by_key(|g| std::cmp::Reverse(g.size));
    update_results(current_groups.clone());

    // --- Phase 6: Full Hashing ---
    let full_hash_fn = |path: &str, _size: u64, expected_mod: u32, expected_cre: u32| {
        calculate_full_hash(path, expected_mod, expected_cre)
            .map_or(HashResult::Error, HashResult::Success)
    };
    let Some(groups) = run_hashing_phase(current_groups, &full_hash_fn, &t!("dedup-phase6-full"))
    else {
        cancel_and_clear();
        return;
    };
    current_groups = groups;
    current_groups.sort_by_key(|g| std::cmp::Reverse(g.size));
    update_results(current_groups.clone());

    // --- Phase 7: Validation ---
    let total_groups = current_groups.len();
    progress.set_name(t!("dedup-phase7-validation"));
    progress.set_total(total_groups as u64);
    progress.set_pos(0);

    let mut final_groups = Vec::new();

    for (grp_idx, group) in current_groups.into_iter().enumerate() {
        if is_cancelled() {
            cancel_and_clear();
            return;
        }

        progress.set_pos(grp_idx as u64);

        let mut validated_nodes = Vec::new();
        let mut validated_file_ids = Vec::new();

        for &node_idx in &group.nodes {
            let path = snapshot.get_full_path(node_idx);
            progress.set_item(path.clone());

            let &(expected_mod, expected_cre) =
                expected_timestamps.get(&node_idx).unwrap_or(&(0, 0));

            if let Some(meta) = std::fs::metadata(&path)
                .ok()
                .filter(|m| m.len() == group.size)
            {
                let modified_ok = meta.modified().map_or(true, |mod_time| {
                    mod_time
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(true, |duration| duration.as_secs() as u32 == expected_mod)
                });
                let created_ok = meta.created().map_or(true, |cre_time| {
                    cre_time
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(true, |duration| duration.as_secs() as u32 == expected_cre)
                });

                if modified_ok && created_ok {
                    let file_id = crate::file_id::get_file_id(std::path::Path::new(&path), &meta);
                    validated_nodes.push(node_idx);
                    validated_file_ids.push(file_id);
                }
            }
        }

        if validated_nodes.len() >= 2 {
            final_groups.push(DuplicateGroup {
                size: group.size,
                nodes: validated_nodes,
                file_ids: validated_file_ids,
            });
        }
    }

    final_groups.sort_by_key(|g| std::cmp::Reverse(g.size));

    update_results(final_groups);
    results.write().finished_in = Some(start_time.elapsed());
    progress.finish();
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::AtomicBool;

    use parking_lot::RwLock;

    use super::*;
    use crate::{
        arena::{FileArenaSnapshot, FileNode, NodeStorage, StringPool, precompute_dir_counts},
        state::SharedState,
    };

    /// Build the same snapshot the scan coordinator would produce for a
    /// directory containing the given `(name, size)` files.
    fn dir_snapshot(dir: &std::path::Path, files: &[(&str, u64)]) -> FileArenaSnapshot {
        let mut pool = StringPool::new();
        let root_id = pool.get_or_insert(dir.to_string_lossy().as_bytes());
        let mut nodes = vec![FileNode::new(root_id, None, true, false, 0, 0)];
        for (i, (name, size)) in files.iter().enumerate() {
            let name_id = pool.get_or_insert(name.as_bytes());
            // Record the same timestamps a real scan would, so dedup's
            // phase-7 validation against the on-disk metadata passes.
            let (modified, created) = std::fs::metadata(dir.join(name)).map_or((0, 0), |meta| {
                (
                    meta.modified()
                        .map_or(0, crate::time_utils::system_time_to_unix_timestamp),
                    meta.created()
                        .map_or(0, crate::time_utils::system_time_to_unix_timestamp),
                )
            });
            let mut node = FileNode::new(name_id, Some(0), false, false, modified, created);
            node.size = *size;
            nodes.push(node);
            let idx = (i + 1) as u32;
            if i == 0 {
                nodes[0].first_child = idx;
            } else {
                nodes[i].next_sibling = idx;
            }
        }
        let dir_counts = precompute_dir_counts(&nodes);
        FileArenaSnapshot {
            nodes: std::sync::Arc::new(NodeStorage::Owned(nodes)),
            string_pool: std::sync::Arc::new(pool),
            dir_counts: std::sync::Arc::new(dir_counts),
            extensions: crate::extensions::ExtensionStore::default(),
        }
    }

    #[test]
    fn test_deduplication_with_hardlink() -> Result<(), crate::EdirstatError> {
        let temp_dir = std::env::current_dir()?
            .join("target")
            .join("test_deduplicator");
        let _ = std::fs::remove_dir_all(&temp_dir); // Clean old
        std::fs::create_dir_all(&temp_dir)?;

        let file1_path = temp_dir.join("file1.txt");
        let file2_path = temp_dir.join("file2.txt");
        let duplicate_path = temp_dir.join("duplicate.txt");

        let content = b"hello identical content! hello identical content!";
        std::fs::write(&file1_path, content)?;
        // Create a hardlink
        std::fs::hard_link(&file1_path, &file2_path)?;
        // Create a regular duplicate file
        std::fs::write(&duplicate_path, content)?;

        let size = content.len() as u64;
        let shared_state = Arc::new(SharedState::new());
        shared_state.store_snapshot(dir_snapshot(
            &temp_dir,
            &[
                ("file1.txt", size),
                ("file2.txt", size),
                ("duplicate.txt", size),
            ],
        ));

        let snapshot = shared_state.current_snapshot.load();
        assert!(!snapshot.nodes.is_empty());

        let results = Arc::new(RwLock::new(DeduplicationResults::default()));
        let cancel = Arc::new(AtomicBool::new(false));
        let progress = atomic_progress::Progress::new_spinner("Deduplicator");
        let config = DeduplicatorConfig {
            min_size: 1,
            ignore_system: false,
            ignore_hidden: false,
        };

        run_deduplication(snapshot.clone(), progress, results.clone(), cancel, config);

        let results_guard = results.read();
        let groups = &results_guard.groups;
        assert_eq!(groups.len(), 1);

        let group = &groups[0];

        assert_eq!(group.nodes.len(), 3);
        assert_eq!(group.file_ids.len(), 3);

        // Verify we have 2 unique inodes
        let mut unique_ids = group.file_ids.clone();

        drop(results_guard);
        unique_ids.sort_unstable();
        unique_ids.dedup();
        assert_eq!(unique_ids.len(), 2);

        // Clean up
        let _ = std::fs::remove_dir_all(&temp_dir);
        Ok(())
    }

    #[test]
    fn test_is_excluded_path_system() {
        assert!(is_excluded_path("/etc/passwd", true, false));
        assert!(is_excluded_path(
            "C:\\System Volume Information\\test",
            true,
            false
        ));
        assert!(is_excluded_path("/var/log/syslog", true, false));
        assert!(!is_excluded_path("/etc/passwd", false, false));
    }

    #[test]
    fn test_is_excluded_path_hidden() {
        assert!(is_excluded_path("/home/tux/.git/config", false, true));
        assert!(is_excluded_path("C:\\foo\\.bar\\test", false, true));
        assert!(!is_excluded_path("/home/tux/.git/config", false, false));
        assert!(!is_excluded_path("/home/tux/normal/path", false, true));
    }

    #[test]
    fn test_is_excluded_path_none() {
        assert!(!is_excluded_path(
            "/home/tux/Documents/test.txt",
            true,
            true
        ));
    }

    #[test]
    fn test_rebuild_flat_rows_empty() {
        let pool = StringPool::new();
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(vec![])),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(vec![]),
        };
        let mut results = DeduplicationResults::default();
        results.rebuild_flat_rows(&snapshot);
        assert!(results.flat_rows.is_empty());
    }

    #[test]
    fn test_rebuild_flat_rows_standard() {
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"/");
        let f1_id = pool.get_or_insert(b"file1.png");
        let f2_id = pool.get_or_insert(b"file2.png");

        let nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(f1_id, Some(0), false, false, 10, 0),
            FileNode::new(f2_id, Some(0), false, false, 20, 0),
        ];

        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(vec![]),
        };

        let mut results = DeduplicationResults {
            groups: vec![DuplicateGroup {
                size: 1000,
                nodes: vec![1, 2],
                file_ids: vec![(0, 0), (0, 0)],
            }],
            flat_rows: vec![],
            finished_in: None,
        };

        results.rebuild_flat_rows(&snapshot);
        assert_eq!(results.flat_rows.len(), 2);

        assert_eq!(results.flat_rows[0].node_idx, 1);
        assert!(results.flat_rows[0].is_original);
        assert_eq!(results.flat_rows[0].reclaimable_str, "1000 B");

        assert_eq!(results.flat_rows[1].node_idx, 2);
        assert!(!results.flat_rows[1].is_original);
        assert_eq!(results.flat_rows[1].reclaimable_str, "1000 B");
    }

    #[test]
    fn test_rebuild_flat_rows_hardlinks() {
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"/");
        let f1_id = pool.get_or_insert(b"file1.png");
        let f2_id = pool.get_or_insert(b"file2.png");

        let nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(f1_id, Some(0), false, false, 10, 0),
            FileNode::new(f2_id, Some(0), false, false, 20, 0),
        ];

        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(vec![]),
        };

        let mut results = DeduplicationResults {
            groups: vec![DuplicateGroup {
                size: 1000,
                nodes: vec![1, 2],
                file_ids: vec![(5, 5), (5, 5)],
            }],
            flat_rows: vec![],
            finished_in: None,
        };

        results.rebuild_flat_rows(&snapshot);
        assert_eq!(results.flat_rows.len(), 2);

        assert_eq!(results.flat_rows[0].node_idx, 1);
        assert!(results.flat_rows[0].is_hardlink);
        assert_eq!(results.flat_rows[0].reclaimable_str, "0 B");

        assert_eq!(results.flat_rows[1].node_idx, 2);
        assert!(results.flat_rows[1].is_hardlink);
        assert_eq!(results.flat_rows[1].reclaimable_str, "0 B");
    }

    #[test]
    fn test_reclaimable_for_selection_is_hardlink_aware() {
        // Nodes 1 and 2 are two links to one inode; 3 is a separate copy;
        // 4 and 5 are a second group whose identities are unknown.
        let results = DeduplicationResults {
            groups: vec![
                DuplicateGroup {
                    size: 1000,
                    nodes: vec![1, 2, 3],
                    file_ids: vec![(5, 5), (5, 5), (5, 6)],
                },
                DuplicateGroup {
                    size: 10,
                    nodes: vec![4, 5],
                    file_ids: vec![],
                },
            ],
            flat_rows: vec![],
            finished_in: None,
        };
        let reclaim = |selected: &[u32]| results.reclaimable_for(|idx| selected.contains(&idx));

        // "All but" keeping one link of the shared inode frees only the separate copy,
        // matching the group's reported reclaimable space.
        assert_eq!(reclaim(&[2, 3, 5]), 1010);
        // Keeping the separate copy frees the shared inode once, not once per link.
        assert_eq!(reclaim(&[1, 2, 4]), 1010);
        // A lone link of a still-referenced inode frees nothing.
        assert_eq!(reclaim(&[1]), 0);
        assert_eq!(reclaim(&[]), 0);
    }

    #[test]
    fn test_deduplication_cancellation_clears_results() -> Result<(), crate::EdirstatError> {
        let temp_dir = std::env::current_dir()?
            .join("target")
            .join("test_deduplicator_cancel");
        let _ = std::fs::remove_dir_all(&temp_dir); // Clean old
        std::fs::create_dir_all(&temp_dir)?;

        let file1_path = temp_dir.join("file1.txt");
        let file2_path = temp_dir.join("file2.txt");

        let content = b"some identical content";
        std::fs::write(&file1_path, content)?;
        std::fs::write(&file2_path, content)?;

        let size = content.len() as u64;
        let shared_state = Arc::new(SharedState::new());
        shared_state.store_snapshot(dir_snapshot(
            &temp_dir,
            &[("file1.txt", size), ("file2.txt", size)],
        ));

        let snapshot = shared_state.current_snapshot.load();
        assert!(!snapshot.nodes.is_empty());

        // Initialize with pre-existing results
        let results = Arc::new(RwLock::new(DeduplicationResults {
            groups: vec![DuplicateGroup {
                size: 10,
                nodes: vec![1, 2],
                file_ids: vec![(0, 0), (0, 0)],
            }],
            flat_rows: vec![],
            finished_in: None,
        }));
        let cancel = Arc::new(AtomicBool::new(true)); // Cancelled immediately
        let progress = atomic_progress::Progress::new_spinner("Deduplicator");
        let config = DeduplicatorConfig {
            min_size: 1,
            ignore_system: false,
            ignore_hidden: false,
        };

        run_deduplication(snapshot.clone(), progress, results.clone(), cancel, config);

        // Results should be cleared
        let results_guard = results.read();
        let groups_is_empty = results_guard.groups.is_empty();
        let flat_rows_is_empty = results_guard.flat_rows.is_empty();
        drop(results_guard);

        assert!(groups_is_empty);
        assert!(flat_rows_is_empty);

        // Clean up
        let _ = std::fs::remove_dir_all(&temp_dir);
        Ok(())
    }

    #[test]
    fn test_is_excluded_path_edge_cases() {
        // "." and ".." segments are not treated as hidden
        assert!(!is_excluded_path("/a/./b", false, true));
        assert!(!is_excluded_path("/a/../b", false, true));
        // Backslash-separated hidden segment
        assert!(is_excluded_path("C:\\data\\.secret\\f.txt", false, true));
        // swapfile / pagefile.sys are system files
        assert!(is_excluded_path("/data/swapfile", true, false));
        assert!(is_excluded_path("C:\\pagefile.sys", true, false));
        // System patterns match case-insensitively
        assert!(is_excluded_path("C:\\$Recycle.Bin\\x", true, false));
        // A clean path is excluded by neither rule
        assert!(!is_excluded_path(
            "/home/tux/Documents/notes.txt",
            true,
            true
        ));
    }

    #[test]
    fn test_rebuild_flat_rows_tie_breaking_and_fallback() {
        let mut pool = StringPool::new();
        let r_id = pool.get_or_insert(b"/");
        let f1_id = pool.get_or_insert(b"medium.txt");
        let f2_id = pool.get_or_insert(b"longer.txt");
        let f3_id = pool.get_or_insert(b"s.txt");

        // All three share modified=100; nodes 2 and 3 also share created=5,
        // so node 3's shorter name breaks that tie.
        let nodes = vec![
            FileNode::new(r_id, None, true, false, 0, 0),
            FileNode::new(f1_id, Some(0), false, false, 100, 10),
            FileNode::new(f2_id, Some(0), false, false, 100, 5),
            FileNode::new(f3_id, Some(0), false, false, 100, 5),
        ];

        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(vec![]),
        };

        // file_ids shorter than nodes -> falls back to all-(0,0) ids.
        let mut results = DeduplicationResults {
            groups: vec![DuplicateGroup {
                size: 1000,
                nodes: vec![1, 2, 3],
                file_ids: vec![],
            }],
            flat_rows: vec![],
            finished_in: None,
        };

        results.rebuild_flat_rows(&snapshot);
        assert_eq!(results.flat_rows.len(), 3);

        // Ascending by (modified, created, name length): node order 3, 2, 1.
        assert_eq!(results.flat_rows[0].node_idx, 3);
        assert!(results.flat_rows[0].is_original);
        assert_eq!(results.flat_rows[1].node_idx, 2);
        assert!(!results.flat_rows[1].is_original);
        assert_eq!(results.flat_rows[2].node_idx, 1);
        assert!(!results.flat_rows[2].is_original);

        // The (0,0) fallback ids mean no node is a hardlink.
        assert!(results.flat_rows.iter().all(|row| !row.is_hardlink));
    }

    #[test]
    fn test_deduplication_groups_identical_files() -> Result<(), crate::EdirstatError> {
        let temp_dir = std::env::current_dir()?
            .join("target")
            .join("test_deduplicator_groups");
        let _ = std::fs::remove_dir_all(&temp_dir); // Clean old
        std::fs::create_dir_all(temp_dir.join("sub1"))?;
        std::fs::create_dir_all(temp_dir.join("sub2"))?;

        // Two identical files in different subdirs, a unique-content file of
        // the same size, and a file below min_size.
        let dup_content = vec![0xAB_u8; 2048];
        let unique_content = vec![0xCD_u8; 2048];
        std::fs::write(temp_dir.join("sub1/dup_a.bin"), &dup_content)?;
        std::fs::write(temp_dir.join("sub2/dup_b.bin"), &dup_content)?;
        std::fs::write(temp_dir.join("sub1/unique.bin"), &unique_content)?;
        std::fs::write(temp_dir.join("sub2/small.bin"), b"tiny")?;

        let shared_state = Arc::new(SharedState::new());
        shared_state.store_snapshot(dir_snapshot(
            &temp_dir,
            &[
                ("sub1/dup_a.bin", 2048),
                ("sub2/dup_b.bin", 2048),
                ("sub1/unique.bin", 2048),
                ("sub2/small.bin", 4),
            ],
        ));
        let snapshot = shared_state.current_snapshot.load();

        let results = Arc::new(RwLock::new(DeduplicationResults::default()));
        let cancel = Arc::new(AtomicBool::new(false));
        let progress = atomic_progress::Progress::new_spinner("Deduplicator");
        let config = DeduplicatorConfig {
            min_size: 1024,
            ignore_system: false,
            ignore_hidden: false,
        };

        run_deduplication(snapshot.clone(), progress, results.clone(), cancel, config);

        let results_guard = results.read();
        assert_eq!(results_guard.groups.len(), 1);
        let mut group_nodes = results_guard.groups[0].nodes.clone();
        drop(results_guard);
        group_nodes.sort_unstable();
        // Exactly the two identical files (node indices 1 and 2) are grouped;
        // the unique and below-min_size files appear in no group.
        assert_eq!(group_nodes, vec![1, 2]);

        // Clean up
        let _ = std::fs::remove_dir_all(&temp_dir);
        Ok(())
    }

    #[test]
    fn test_deduplication_detects_post_snapshot_modification() -> Result<(), crate::EdirstatError> {
        let temp_dir = std::env::current_dir()?
            .join("target")
            .join("test_deduplicator_mtime");
        let _ = std::fs::remove_dir_all(&temp_dir); // Clean old
        std::fs::create_dir_all(&temp_dir)?;

        let file1_path = temp_dir.join("same_a.txt");
        let file2_path = temp_dir.join("same_b.txt");

        let content = vec![0x42_u8; 2048];
        std::fs::write(&file1_path, &content)?;
        std::fs::write(&file2_path, &content)?;

        let size = content.len() as u64;
        let shared_state = Arc::new(SharedState::new());
        shared_state.store_snapshot(dir_snapshot(
            &temp_dir,
            &[("same_a.txt", size), ("same_b.txt", size)],
        ));
        let snapshot = shared_state.current_snapshot.load();

        // Change one file's mtime after the snapshot recorded it, so the
        // timestamp validation in the hashing phases drops it as stale.
        let new_mtime = std::time::SystemTime::now() + std::time::Duration::from_secs(3600);
        std::fs::OpenOptions::new()
            .write(true)
            .open(&file1_path)?
            .set_modified(new_mtime)?;

        let results = Arc::new(RwLock::new(DeduplicationResults::default()));
        let cancel = Arc::new(AtomicBool::new(false));
        let progress = atomic_progress::Progress::new_spinner("Deduplicator");
        let config = DeduplicatorConfig {
            min_size: 1024,
            ignore_system: false,
            ignore_hidden: false,
        };

        run_deduplication(snapshot.clone(), progress, results.clone(), cancel, config);

        let results_guard = results.read();
        let groups_is_empty = results_guard.groups.is_empty();
        drop(results_guard);

        // The stale file is dropped, leaving no duplicate pair behind.
        assert!(groups_is_empty);

        // Clean up
        let _ = std::fs::remove_dir_all(&temp_dir);
        Ok(())
    }

    #[test]
    fn test_deduplication_ignores_special_dataless_and_no_permission_files()
    -> Result<(), crate::EdirstatError> {
        let temp_dir = std::env::current_dir()?
            .join("target")
            .join("test_deduplicator_special_dataless");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir)?;

        let content = vec![0xEF_u8; 2048];
        std::fs::write(temp_dir.join("valid_a.bin"), &content)?;
        std::fs::write(temp_dir.join("cloud_b.bin"), &content)?;
        std::fs::write(temp_dir.join("special_c.bin"), &content)?;
        std::fs::write(temp_dir.join("no_perm_d.bin"), &content)?;

        let shared_state = Arc::new(SharedState::new());
        let mut snap = dir_snapshot(
            &temp_dir,
            &[
                ("valid_a.bin", 2048),
                ("cloud_b.bin", 2048),
                ("special_c.bin", 2048),
                ("no_perm_d.bin", 2048),
            ],
        );

        let mut nodes = snap.nodes.to_vec();
        nodes[2].flags |= FileNode::FLAG_DATALESS;
        nodes[3].flags |= FileNode::FLAG_SPECIAL;
        nodes[4].flags |= FileNode::FLAG_NO_PERMISSION;
        snap.nodes = std::sync::Arc::new(NodeStorage::Owned(nodes));

        shared_state.store_snapshot(snap);
        let snapshot = shared_state.current_snapshot.load();

        let results = Arc::new(RwLock::new(DeduplicationResults::default()));
        let cancel = Arc::new(AtomicBool::new(false));
        let progress = atomic_progress::Progress::new_spinner("Deduplicator");
        let config = DeduplicatorConfig {
            min_size: 1024,
            ignore_system: false,
            ignore_hidden: false,
        };

        run_deduplication(snapshot.clone(), progress, results.clone(), cancel, config);

        let results_guard = results.read();
        let groups_is_empty = results_guard.groups.is_empty();
        drop(results_guard);
        assert!(groups_is_empty);

        let _ = std::fs::remove_dir_all(&temp_dir);
        Ok(())
    }
}
