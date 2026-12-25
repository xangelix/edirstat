use std::{
    borrow::Cow,
    sync::{Arc, atomic::Ordering},
};

use eframe::egui;
use fluent_zero::t;

use super::{
    GuiApp,
    extensions::{ExtensionTotals, change_extension_totals},
    theme,
};
use crate::arena::{FileArenaSnapshot, NodeStorage, SizeMetric, precompute_dir_counts};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActiveModal {
    Delete,
    Trash,
    About,
    DeleteDuplicates,
    TrashDuplicates,
    HardlinkDuplicates,
    SoftlinkDuplicates,
    DockerDeleteResource {
        targets: Vec<super::docker::DockerDeleteTarget>,
    },
    HowItWorks,
    AdminWarning,
    Processing(String),
    ScanOptions,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LicenseTab {
    #[default]
    Edirstat,
    ThirdParty,
}

pub const EDIRSTAT_LICENSE: &str = include_str!("../../assets/LICENSE");

/// `indices` once each, without those that are inside another of them.
fn outermost(nodes: &[crate::arena::FileNode], indices: &[u32]) -> Vec<u32> {
    let indices: std::collections::HashSet<u32> = indices.iter().copied().collect();
    let mut roots: Vec<u32> = crate::stats::treemap::get_selection_roots(nodes, &indices)
        .into_iter()
        .collect();
    roots.sort_unstable();
    roots
}

/// `indices` and everything inside them.
pub(crate) fn with_descendants(
    nodes: &[crate::arena::FileNode],
    indices: &[u32],
) -> std::collections::HashSet<u32> {
    let mut all = outermost(nodes, indices);
    for idx in all.clone() {
        collect_descendants(nodes, idx, &mut all);
    }
    all.into_iter().collect()
}

fn collect_descendants(nodes: &[crate::arena::FileNode], idx: u32, out: &mut Vec<u32>) {
    if idx as usize >= nodes.len() {
        return;
    }
    let mut curr = nodes[idx as usize].first_child;
    while curr != crate::arena::NO_INDEX {
        if curr as usize >= nodes.len() {
            break;
        }
        out.push(curr);
        collect_descendants(nodes, curr, out);
        curr = nodes[curr as usize].next_sibling;
    }
}

/// Detach `idx` from its parent's child chain in-place.
///
/// Walks the parent's children to find the predecessor of `idx` and splices
/// `idx` out, or skips `idx` as the parent's new `first_child` if it was first.
/// Does not mutate `idx`'s own fields — the caller is responsible for zeroing
/// them. Returns `true` if `idx` was found and unlinked.
const fn unlink_child(nodes: &mut [crate::arena::FileNode], idx: u32) -> bool {
    const NO_INDEX: u32 = crate::arena::NO_INDEX;
    if idx as usize >= nodes.len() {
        return false;
    }
    let parent = nodes[idx as usize].parent;
    if parent == NO_INDEX || parent as usize >= nodes.len() {
        return false; // root or already detached
    }
    let successor = nodes[idx as usize].next_sibling;
    if nodes[parent as usize].first_child == idx {
        nodes[parent as usize].first_child = successor;
        return true;
    }
    let mut prev = nodes[parent as usize].first_child;
    while prev != NO_INDEX && (prev as usize) < nodes.len() {
        let following = nodes[prev as usize].next_sibling;
        if following == idx {
            nodes[prev as usize].next_sibling = successor;
            return true;
        }
        prev = following;
    }
    false
}

struct WalkCtx<'a> {
    cloned_nodes: &'a mut Vec<crate::arena::FileNode>,
    string_pool: &'a mut crate::arena::StringPool,
    last_child_map: &'a mut Vec<u32>,
    traversal_stats: &'a crate::state::TraversalStats,
    ancestors: &'a mut smallvec::SmallVec<[(u64, u64); 16]>,
    metric: SizeMetric,
    /// A file with content may have no blocks where the folder is: its length has to do.
    blockless: bool,
}

fn walk_dir(dir_path: &std::path::Path, parent_idx: u32, dir_idx: u32, ctx: &mut WalkCtx<'_>) {
    let Ok(entries) = std::fs::read_dir(dir_path) else {
        return;
    };
    ctx.traversal_stats
        .dirs_scanned
        .fetch_add(1, Ordering::SeqCst);

    for entry_res in entries {
        let Ok(entry) = entry_res else {
            continue;
        };
        let Some(mut meta) = crate::arena::EntryMetadata::from_dir_entry(&entry) else {
            continue;
        };
        if ctx.blockless && meta.on_disk == 0 {
            meta.on_disk = meta.len;
        }

        // Cycle Detection
        if meta.file_id != (0, 0) && ctx.ancestors.contains(&meta.file_id) {
            continue;
        }

        let name_id = ctx.string_pool.get_or_insert(meta.name.as_bytes());
        let child_idx = ctx.cloned_nodes.len() as u32;

        let node =
            crate::arena::FileNode::from_metadata(name_id, Some(parent_idx), &meta, ctx.metric);
        let size = node.size;
        ctx.cloned_nodes.push(node);
        ctx.last_child_map.push(crate::arena::NO_INDEX);

        // Connect to parent sibling chain
        let p_idx = parent_idx as usize;
        let last_child = ctx.last_child_map[p_idx];
        if last_child == crate::arena::NO_INDEX {
            ctx.cloned_nodes[p_idx].first_child = child_idx;
        } else {
            ctx.cloned_nodes[last_child as usize].next_sibling = child_idx;
        }
        ctx.last_child_map[p_idx] = child_idx;

        if meta.is_dir {
            if meta.file_id != (0, 0) {
                ctx.ancestors.push(meta.file_id);
            }
            walk_dir(&entry.path(), child_idx, dir_idx, ctx);
            if meta.file_id != (0, 0) {
                ctx.ancestors.pop();
            }
        } else {
            ctx.traversal_stats
                .files_scanned
                .fetch_add(1, Ordering::SeqCst);
            ctx.traversal_stats
                .bytes_scanned
                .fetch_add(size, Ordering::SeqCst);

            // Propagate size and count upwards through parent indices up to dir_idx
            let mut current_idx = Some(parent_idx);
            while let Some(idx) = current_idx {
                let folder = &mut ctx.cloned_nodes[idx as usize];
                folder.size += size;
                folder.set_file_count(folder.file_count() + 1);
                if idx == dir_idx {
                    break;
                }
                current_idx = ctx.cloned_nodes[idx as usize].parent_opt();
            }
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct SystemDrive {
    pub name: String,
    pub mount_point: std::path::PathBuf,
    pub fs_type: String,
    pub total_bytes: u64,
    pub available_bytes: u64,
    pub is_removable: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct QuickLocation {
    pub label_key: &'static str,
    pub path: std::path::PathBuf,
}

impl QuickLocation {
    pub fn display_label(&self) -> std::borrow::Cow<'static, str> {
        match self.label_key {
            "home" => t!("quick-loc-home"),
            "documents" => t!("quick-loc-documents"),
            "downloads" => t!("quick-loc-downloads"),
            "desktop" => t!("quick-loc-desktop"),
            "pictures" => t!("quick-loc-pictures"),
            _ => std::borrow::Cow::Borrowed(""),
        }
    }
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn get_detected_drives(force_refresh: bool) -> Vec<SystemDrive> {
    use std::{
        cell::RefCell,
        time::{Duration, Instant},
    };

    thread_local! {
        static CACHE: RefCell<Option<(Instant, Vec<SystemDrive>)>> = const { RefCell::new(None) };
    }

    CACHE.with(|cache| {
        let mut borrow = cache.borrow_mut();
        if !force_refresh
            && let Some((last_update, ref drives)) = *borrow
            && last_update.elapsed() < Duration::from_secs(10)
        {
            return drives.clone();
        }

        let disks = sysinfo::Disks::new_with_refreshed_list();
        let mut drives = Vec::new();
        for disk in &disks {
            let mut fs_str = disk.file_system().to_string_lossy().into_owned();
            let fs_lower = fs_str.to_lowercase();
            if matches!(
                fs_lower.as_str(),
                "tmpfs"
                    | "proc"
                    | "sysfs"
                    | "devtmpfs"
                    | "devfs"
                    | "cgroup"
                    | "pstore"
                    | "overlay"
                    | "squashfs"
                    | "nsfs"
                    | "ramfs"
            ) {
                continue;
            }

            if fs_lower == "fuseblk"
                && edirstat_core::fs_utils::find_mft_file(disk.mount_point()).is_some()
            {
                fs_str = "ntfs-3g".to_string();
            }

            let mount_str = disk.mount_point().to_string_lossy();
            let name_str = disk.name().to_string_lossy();

            let name = if name_str.trim().is_empty() || name_str == mount_str {
                if mount_str == "/" {
                    t!("modal-scan-options-root-system").to_string()
                } else {
                    disk.mount_point()
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .filter(|n| !n.trim().is_empty())
                        .unwrap_or_else(|| mount_str.into_owned())
                }
            } else {
                name_str.trim().to_string()
            };

            drives.push(SystemDrive {
                name,
                mount_point: disk.mount_point().to_path_buf(),
                fs_type: fs_str,
                total_bytes: disk.total_space(),
                available_bytes: disk.available_space(),
                is_removable: disk.is_removable(),
            });
        }
        drives.sort_by(|a, b| a.mount_point.cmp(&b.mount_point));
        *borrow = Some((Instant::now(), drives.clone()));
        drives
    })
}

#[cfg(target_family = "wasm")]
pub(crate) fn get_detected_drives(_force_refresh: bool) -> Vec<SystemDrive> {
    Vec::new()
}

#[cfg(not(target_family = "wasm"))]
pub(crate) fn get_quick_locations() -> Vec<QuickLocation> {
    use std::cell::RefCell;

    thread_local! {
        static CACHE: RefCell<Option<Vec<QuickLocation>>> = const { RefCell::new(None) };
    }

    CACHE.with(|cache| {
        let mut borrow = cache.borrow_mut();
        if let Some(ref locs) = *borrow {
            return locs.clone();
        }

        let mut locs = Vec::new();
        if let Some(user_dirs) = directories::UserDirs::new() {
            locs.push(QuickLocation {
                label_key: "home",
                path: user_dirs.home_dir().to_path_buf(),
            });
            if let Some(p) = user_dirs.document_dir() {
                locs.push(QuickLocation {
                    label_key: "documents",
                    path: p.to_path_buf(),
                });
            }
            if let Some(p) = user_dirs.download_dir() {
                locs.push(QuickLocation {
                    label_key: "downloads",
                    path: p.to_path_buf(),
                });
            }
            if let Some(p) = user_dirs.desktop_dir() {
                locs.push(QuickLocation {
                    label_key: "desktop",
                    path: p.to_path_buf(),
                });
            }
            if let Some(p) = user_dirs.picture_dir() {
                locs.push(QuickLocation {
                    label_key: "pictures",
                    path: p.to_path_buf(),
                });
            }
        } else if let Ok(home) = std::env::var("HOME") {
            locs.push(QuickLocation {
                label_key: "home",
                path: std::path::PathBuf::from(home),
            });
        }
        *borrow = Some(locs.clone());
        locs
    })
}

#[cfg(target_family = "wasm")]
pub(crate) fn get_quick_locations() -> Vec<QuickLocation> {
    Vec::new()
}

impl GuiApp {
    /// Performs a zero-copy update to the active snapshot by unlinking deleted nodes,
    /// backtracking size weights up to the root, and swapping the updated tree structure.
    pub(crate) fn remove_nodes_from_snapshot(&mut self, target_indices: &[u32]) {
        let current_snap = self.shared_state.current_snapshot.load();
        let targets = outermost(&current_snap.nodes, target_indices);
        if targets.is_empty() {
            return;
        }

        let mut cloned_nodes = current_snap.nodes.to_vec();
        let mut files_removed = 0;
        let mut dirs_removed = 0;
        let mut bytes_removed = 0u64;
        let mut extensions_removed = ExtensionTotals::default();

        for node_idx in targets {
            let mut gone = vec![node_idx];
            collect_descendants(&cloned_nodes, node_idx, &mut gone);
            let mut files = 0u32;
            for &idx in &gone {
                let node = &cloned_nodes[idx as usize];
                if node.is_directory() {
                    dirs_removed += 1;
                } else {
                    files += 1;
                    let name = current_snap.string_pool.get(node.name_id).unwrap_or("");
                    extensions_removed.add(name, node.size);
                }
            }
            files_removed += files as usize;

            // Take the size and the files off every folder above
            let size = cloned_nodes[node_idx as usize].size;
            bytes_removed += size;
            let mut parent = cloned_nodes[node_idx as usize].parent_opt();
            while let Some(idx) = parent {
                let folder = &mut cloned_nodes[idx as usize];
                folder.size = folder.size.saturating_sub(size);
                folder.set_file_count(folder.file_count().saturating_sub(files));
                parent = folder.parent_opt();
            }

            unlink_child(&mut cloned_nodes, node_idx);
            for idx in gone {
                cloned_nodes[idx as usize].retire();
            }
        }

        let scan_stats = &self.shared_state.scan_stats;
        scan_stats
            .files_scanned
            .fetch_sub(files_removed, Ordering::SeqCst);
        scan_stats
            .dirs_scanned
            .fetch_sub(dirs_removed, Ordering::SeqCst);
        scan_stats
            .bytes_scanned
            .fetch_sub(bytes_removed, Ordering::SeqCst);
        change_extension_totals(
            &self.shared_state,
            &extensions_removed,
            ExtensionTotals::default(),
        );

        // Clear chart caches to force re-computation
        self.size_dist_chart.cached_counts = None;
        self.dir_comp_chart.children_composition.clear();

        let dir_counts = Arc::new(precompute_dir_counts(&cloned_nodes));
        let new_snapshot = crate::arena::FileArenaSnapshot {
            nodes: std::sync::Arc::new(NodeStorage::Owned(cloned_nodes)),
            string_pool: current_snap.string_pool.clone(),
            dir_counts,
            extensions: current_snap.extensions.clone(),
        };
        self.shared_state.store_snapshot(new_snapshot);
    }

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn execute_deletion(
        &mut self,
        target_indices: &[u32],
        to_trash: bool,
        ctx: &egui::Context,
    ) {
        if target_indices.is_empty() {
            return;
        }

        let snapshot = self.shared_state.current_snapshot.load().clone();

        let mut targets = Vec::new();
        for &idx in target_indices {
            let path_str = snapshot.get_full_path(idx);
            let path_buf = std::path::PathBuf::from(path_str);
            if path_buf.file_name().is_none() {
                continue;
            }
            targets.push((idx, path_buf));
        }

        let msg = if to_trash {
            t!("modal-processing-trash").into_owned()
        } else {
            t!("modal-processing-deletion").into_owned()
        };
        self.active_modal = Some(ActiveModal::Processing(msg));

        let command_tx = self.command_tx.clone();
        let ctx_clone = ctx.clone();
        let snapshot_clone = snapshot;

        std::thread::spawn(move || {
            let mut successfully_deleted = Vec::new();
            let mut failures = Vec::new();

            for (idx, path) in targets {
                match path.symlink_metadata() {
                    Ok(meta) => {
                        let result = if to_trash {
                            delete_to_trash(&path)
                        } else if meta.is_dir() {
                            std::fs::remove_dir_all(&path)
                                .map_err(|e| (e.to_string(), is_permission_denied_io(&e)))
                        } else {
                            std::fs::remove_file(&path)
                                .map_err(|e| (e.to_string(), is_permission_denied_io(&e)))
                        };

                        if let Err((err_msg, is_perm)) = result {
                            println!(
                                "Failed to delete/trash path {}: {}",
                                path.display(),
                                err_msg
                            );
                            failures.push((path.to_string_lossy().into_owned(), err_msg, is_perm));
                        } else {
                            successfully_deleted.push(idx);
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                        successfully_deleted.push(idx);
                    }
                    Err(e) => {
                        let is_perm = is_permission_denied_io(&e);
                        failures.push((
                            path.to_string_lossy().into_owned(),
                            e.to_string(),
                            is_perm,
                        ));
                    }
                }
            }

            let result = crate::gui::operations::BackgroundOpResult::Deletion {
                successfully_deleted,
                failures,
                to_trash,
                snapshot: snapshot_clone,
            };

            let _ = command_tx.send(crate::gui::operations::AppCommand::BackgroundOpCompleted(
                result,
            ));
            ctx_clone.request_repaint();
        });
    }

    #[cfg(target_family = "wasm")]
    pub(crate) fn execute_deletion(
        &mut self,
        _target_indices: &[u32],
        _to_trash: bool,
        _ctx: &egui::Context,
    ) {
    }

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn execute_hardlinking(&mut self, target_indices: &[u32], ctx: &egui::Context) {
        if target_indices.is_empty() {
            return;
        }

        let snapshot = self.shared_state.current_snapshot.load().clone();

        let mut links = Vec::new();
        let mut failures = Vec::new();

        for &idx in target_indices {
            let Some(group) = self
                .deduplicator_results
                .read()
                .groups
                .iter()
                .find(|g| g.nodes.contains(&idx))
                .cloned()
            else {
                failures.push((
                    format!("Index {idx}"),
                    "Not found in any duplicate group".to_string(),
                    false,
                ));
                continue;
            };

            // Find a source node in the group that is NOT being replaced to link against
            let Some(&src_idx) = group.nodes.iter().find(|&&n| !target_indices.contains(&n)) else {
                failures.push((
                    format!("Index {idx}"),
                    "No remaining source file in group".to_string(),
                    false,
                ));
                continue;
            };

            let src_path_str = snapshot.get_full_path(src_idx);
            let dst_path_str = snapshot.get_full_path(idx);
            let src_path = std::path::PathBuf::from(src_path_str);
            let dst_path = std::path::PathBuf::from(dst_path_str);
            if src_path.file_name().is_none() || dst_path.file_name().is_none() {
                failures.push((
                    format!("Index {idx}"),
                    "Invalid system root or empty path".to_string(),
                    false,
                ));
                continue;
            }
            links.push((idx, src_path, dst_path));
        }

        // Set modal state
        self.active_modal = Some(ActiveModal::Processing(
            t!("modal-processing-hardlink").into_owned(),
        ));

        let command_tx = self.command_tx.clone();
        let ctx_clone = ctx.clone();
        let snapshot_clone = snapshot;

        std::thread::spawn(move || {
            let mut successfully_linked = Vec::new();

            for (idx, src_path, dst_path) in links {
                if src_path.exists() && dst_path.exists() {
                    let temp_dst = dst_path.with_extension("tmp_hl_bak");
                    match std::fs::rename(&dst_path, &temp_dst) {
                        Err(e) => {
                            failures.push((
                                dst_path.to_string_lossy().into_owned(),
                                e.to_string(),
                                is_permission_denied_io(&e),
                            ));
                        }
                        Ok(()) => {
                            match std::fs::hard_link(&src_path, &dst_path) {
                                Ok(()) => {
                                    let _ = std::fs::remove_file(&temp_dst);
                                    successfully_linked.push(idx);
                                }
                                Err(e) => {
                                    // Restore backup on failure
                                    let _ = std::fs::rename(&temp_dst, &dst_path);
                                    failures.push((
                                        dst_path.to_string_lossy().into_owned(),
                                        format!("Failed to create hard link: {e}"),
                                        is_permission_denied_io(&e),
                                    ));
                                }
                            }
                        }
                    }
                } else {
                    failures.push((
                        dst_path.to_string_lossy().into_owned(),
                        "Source or destination path does not exist".to_string(),
                        false,
                    ));
                }
            }

            let result = crate::gui::operations::BackgroundOpResult::Hardlinking {
                successfully_linked,
                failures,
                snapshot: snapshot_clone,
            };

            let _ = command_tx.send(crate::gui::operations::AppCommand::BackgroundOpCompleted(
                result,
            ));
            ctx_clone.request_repaint();
        });
    }

    #[cfg(target_family = "wasm")]
    pub(crate) fn execute_hardlinking(&mut self, _target_indices: &[u32], _ctx: &egui::Context) {}

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn execute_softlinking(&mut self, target_indices: &[u32], ctx: &egui::Context) {
        if target_indices.is_empty() {
            return;
        }

        let snapshot = self.shared_state.current_snapshot.load().clone();

        let mut links = Vec::new();
        let mut failures = Vec::new();

        for &idx in target_indices {
            let Some(group) = self
                .deduplicator_results
                .read()
                .groups
                .iter()
                .find(|g| g.nodes.contains(&idx))
                .cloned()
            else {
                failures.push((
                    format!("Index {idx}"),
                    "Not found in any duplicate group".to_string(),
                    false,
                ));
                continue;
            };

            // Find a source node in the group that is NOT being replaced to link against
            let Some(&src_idx) = group.nodes.iter().find(|&&n| !target_indices.contains(&n)) else {
                failures.push((
                    format!("Index {idx}"),
                    "No remaining source file in group".to_string(),
                    false,
                ));
                continue;
            };

            let src_path_str = snapshot.get_full_path(src_idx);
            let dst_path_str = snapshot.get_full_path(idx);
            let src_path = std::path::PathBuf::from(src_path_str);
            let dst_path = std::path::PathBuf::from(dst_path_str);
            if src_path.file_name().is_none() || dst_path.file_name().is_none() {
                failures.push((
                    format!("Index {idx}"),
                    "Invalid system root or empty path".to_string(),
                    false,
                ));
                continue;
            }
            links.push((idx, src_path, dst_path));
        }

        // Set modal state
        self.active_modal = Some(ActiveModal::Processing(
            t!("modal-processing-softlink").into_owned(),
        ));

        let command_tx = self.command_tx.clone();
        let ctx_clone = ctx.clone();
        let snapshot_clone = snapshot;

        std::thread::spawn(move || {
            let mut successfully_linked = Vec::new();

            for (idx, src_path, dst_path) in links {
                if src_path.exists() && dst_path.exists() {
                    let temp_dst = dst_path.with_extension("tmp_sl_bak");
                    if let Err(e) = std::fs::rename(&dst_path, &temp_dst) {
                        failures.push((
                            dst_path.to_string_lossy().into_owned(),
                            e.to_string(),
                            is_permission_denied_io(&e),
                        ));
                    } else {
                        let symlink_result = Self::symlink(&src_path, &dst_path);
                        match symlink_result {
                            Ok(()) => {
                                let _ = std::fs::remove_file(&temp_dst);
                                successfully_linked.push(idx);
                            }
                            Err(e) => {
                                // Restore backup on failure
                                let _ = std::fs::rename(&temp_dst, &dst_path);
                                failures.push((
                                    dst_path.to_string_lossy().into_owned(),
                                    format!("Failed to create symlink: {e}"),
                                    is_permission_denied_io(&e),
                                ));
                            }
                        }
                    }
                } else {
                    failures.push((
                        dst_path.to_string_lossy().into_owned(),
                        "Source or destination path does not exist".to_string(),
                        false,
                    ));
                }
            }

            let result = crate::gui::operations::BackgroundOpResult::Softlinking {
                successfully_linked,
                failures,
                snapshot: snapshot_clone,
            };

            let _ = command_tx.send(crate::gui::operations::AppCommand::BackgroundOpCompleted(
                result,
            ));
            ctx_clone.request_repaint();
        });
    }

    #[cfg(target_family = "wasm")]
    pub(crate) fn execute_softlinking(&mut self, _target_indices: &[u32], _ctx: &egui::Context) {}

    #[cfg(all(target_family = "unix", not(target_family = "wasm")))]
    fn symlink(src_path: &std::path::Path, dst_path: &std::path::Path) -> std::io::Result<()> {
        std::os::unix::fs::symlink(src_path, dst_path)
    }

    #[cfg(target_family = "windows")]
    fn symlink(src_path: &std::path::Path, dst_path: &std::path::Path) -> std::io::Result<()> {
        std::os::windows::fs::symlink_file(src_path, dst_path)
    }

    #[cfg(all(not(any(unix, windows)), not(target_family = "wasm")))]
    fn symlink(_src_path: &std::path::Path, _dst_path: &std::path::Path) -> std::io::Result<()> {
        Err(std::io::Error::new(
            std::io::ErrorKind::Unsupported,
            "Symlinks not supported on this platform",
        ))
    }

    pub fn render_modals(&mut self, ctx: &egui::Context, snapshot: &FileArenaSnapshot) {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        enum DeletionAction {
            DeleteMultiple,
            TrashMultiple,
            DeleteDuplicates,
            TrashDuplicates,
            HardlinkDuplicates,
            SoftlinkDuplicates,
        }

        struct ModalConfig {
            title: Cow<'static, str>,
            border_color: egui::Color32,
            warning_color: egui::Color32,
            header: String,
            info_msg: String,
            warning_msg: Cow<'static, str>,
            checkbox_label: Cow<'static, str>,
            confirm_button_text: Cow<'static, str>,
            paths: Vec<String>,
            action: DeletionAction,
        }

        let modal_config = match self.active_modal {
            Some(ActiveModal::Delete) => {
                let idxs = &self.delete_node_indices;
                if idxs.is_empty() {
                    None
                } else {
                    let total_size: u64 = idxs
                        .iter()
                        .map(|&idx| snapshot.nodes[idx as usize].size)
                        .sum();
                    let size_str = prettier_bytes::ByteFormatter::new()
                        .format(total_size)
                        .to_string();
                    let paths: Vec<String> = idxs
                        .iter()
                        .map(|&idx| {
                            crate::arena::clean_unc_path(&snapshot.get_full_path(idx)).into_owned()
                        })
                        .collect();
                    Some(ModalConfig {
                        title: t!("modal-delete-title"),
                        border_color: theme::get_deletion_border(),
                        warning_color: theme::get_deletion_warning(),
                        header: t!("modal-delete-header").into_owned(),
                        info_msg: t!("modal-delete-info", { "size" => size_str.as_str() })
                            .into_owned(),
                        warning_msg: t!("modal-delete-warning"),
                        checkbox_label: t!("modal-delete-checkbox"),
                        confirm_button_text: t!("modal-delete-confirm"),
                        paths,
                        action: DeletionAction::DeleteMultiple,
                    })
                }
            }
            Some(ActiveModal::Trash) => {
                let idxs = &self.delete_node_indices;
                if idxs.is_empty() {
                    None
                } else {
                    let total_size: u64 = idxs
                        .iter()
                        .map(|&idx| snapshot.nodes[idx as usize].size)
                        .sum();
                    let size_str = prettier_bytes::ByteFormatter::new()
                        .format(total_size)
                        .to_string();
                    let paths: Vec<String> = idxs
                        .iter()
                        .map(|&idx| {
                            crate::arena::clean_unc_path(&snapshot.get_full_path(idx)).into_owned()
                        })
                        .collect();
                    Some(ModalConfig {
                        title: t!("modal-trash-title"),
                        border_color: theme::get_trash_border(),
                        warning_color: theme::get_trash_warning(),
                        header: t!("modal-trash-header").into_owned(),
                        info_msg: t!("modal-trash-info", { "size" => size_str.as_str() })
                            .into_owned(),
                        warning_msg: t!("modal-trash-warning"),
                        checkbox_label: t!("modal-trash-checkbox"),
                        confirm_button_text: t!("modal-trash-confirm"),
                        paths,
                        action: DeletionAction::TrashMultiple,
                    })
                }
            }
            Some(ActiveModal::DeleteDuplicates) => {
                let idxs = &self.delete_duplicates_indices;
                if idxs.is_empty() {
                    None
                } else {
                    // Space actually freed: a hardlinked file's data stays until its last link goes.
                    let selected: std::collections::HashSet<u32> = idxs.iter().copied().collect();
                    let total_size = self
                        .deduplicator_results
                        .read()
                        .reclaimable_for(|idx| selected.contains(&idx));
                    let size_str = prettier_bytes::ByteFormatter::new()
                        .format(total_size)
                        .to_string();
                    let paths = idxs
                        .iter()
                        .map(|&idx| {
                            crate::arena::clean_unc_path(&snapshot.get_full_path(idx)).into_owned()
                        })
                        .collect();
                    Some(ModalConfig {
                        title: t!("modal-delete-duplicates-title"),
                        border_color: theme::get_deletion_border(),
                        warning_color: theme::get_deletion_warning(),
                        header: t!("modal-delete-duplicates-header").into_owned(),
                        info_msg:
                            t!("modal-delete-duplicates-info", { "size" => size_str.as_str() })
                                .into_owned(),
                        warning_msg: t!("modal-delete-duplicates-warning"),
                        checkbox_label: t!("modal-delete-duplicates-checkbox"),
                        confirm_button_text: t!("modal-delete-duplicates-confirm"),
                        paths,
                        action: DeletionAction::DeleteDuplicates,
                    })
                }
            }
            Some(ActiveModal::TrashDuplicates) => {
                let idxs = &self.delete_duplicates_indices;
                if idxs.is_empty() {
                    None
                } else {
                    // Space actually freed: a hardlinked file's data stays until its last link goes.
                    let selected: std::collections::HashSet<u32> = idxs.iter().copied().collect();
                    let total_size = self
                        .deduplicator_results
                        .read()
                        .reclaimable_for(|idx| selected.contains(&idx));
                    let size_str = prettier_bytes::ByteFormatter::new()
                        .format(total_size)
                        .to_string();
                    let paths = idxs
                        .iter()
                        .map(|&idx| {
                            crate::arena::clean_unc_path(&snapshot.get_full_path(idx)).into_owned()
                        })
                        .collect();
                    Some(ModalConfig {
                        title: t!("modal-trash-duplicates-title"),
                        border_color: theme::get_trash_border(),
                        warning_color: theme::get_trash_warning(),
                        header: t!("modal-trash-duplicates-header").into_owned(),
                        info_msg:
                            t!("modal-trash-duplicates-info", { "size" => size_str.as_str() })
                                .into_owned(),
                        warning_msg: t!("modal-trash-duplicates-warning"),
                        checkbox_label: t!("modal-trash-duplicates-checkbox"),
                        confirm_button_text: t!("modal-trash-duplicates-confirm"),
                        paths,
                        action: DeletionAction::TrashDuplicates,
                    })
                }
            }
            Some(ActiveModal::HardlinkDuplicates) => {
                let idxs = &self.delete_duplicates_indices;
                if idxs.is_empty() {
                    None
                } else {
                    let total_size: u64 = idxs
                        .iter()
                        .map(|&idx| snapshot.nodes[idx as usize].size)
                        .sum();
                    let size_str = prettier_bytes::ByteFormatter::new()
                        .format(total_size)
                        .to_string();
                    let paths = idxs
                        .iter()
                        .map(|&idx| {
                            crate::arena::clean_unc_path(&snapshot.get_full_path(idx)).into_owned()
                        })
                        .collect();
                    Some(ModalConfig {
                        title: t!("modal-hardlink-duplicates-title"),
                        border_color: theme::get_button_orange(),
                        warning_color: theme::get_button_orange_hover(),
                        header: t!("modal-hardlink-duplicates-header").into_owned(),
                        info_msg: t!("modal-hardlink-duplicates-info", {
                            "count" => idxs.len(),
                            "size" => size_str.as_str()
                        })
                        .into_owned(),
                        warning_msg: t!("modal-hardlink-duplicates-warning"),
                        checkbox_label: t!("modal-hardlink-duplicates-checkbox"),
                        confirm_button_text: t!("modal-hardlink-duplicates-confirm"),
                        paths,
                        action: DeletionAction::HardlinkDuplicates,
                    })
                }
            }
            Some(ActiveModal::SoftlinkDuplicates) => {
                let idxs = &self.delete_duplicates_indices;
                if idxs.is_empty() {
                    None
                } else {
                    let total_size: u64 = idxs
                        .iter()
                        .map(|&idx| snapshot.nodes[idx as usize].size)
                        .sum();
                    let size_str = prettier_bytes::ByteFormatter::new()
                        .format(total_size)
                        .to_string();
                    let paths = idxs
                        .iter()
                        .map(|&idx| {
                            crate::arena::clean_unc_path(&snapshot.get_full_path(idx)).into_owned()
                        })
                        .collect();
                    Some(ModalConfig {
                        title: t!("modal-softlink-duplicates-title"),
                        border_color: theme::get_button_orange(),
                        warning_color: theme::get_button_orange_hover(),
                        header: t!("modal-softlink-duplicates-header").into_owned(),
                        info_msg: t!("modal-softlink-duplicates-info", {
                            "count" => idxs.len(),
                            "size" => size_str.as_str()
                        })
                        .into_owned(),
                        warning_msg: t!("modal-softlink-duplicates-warning"),
                        checkbox_label: t!("modal-softlink-duplicates-checkbox"),
                        confirm_button_text: t!("modal-softlink-duplicates-confirm"),
                        paths,
                        action: DeletionAction::SoftlinkDuplicates,
                    })
                }
            }
            _ => None,
        };

        if let Some(cfg) = modal_config {
            let mut open = true;
            egui::Window::new(cfg.title)
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .collapsible(false)
                .resizable(!cfg.paths.is_empty())
                .default_width(550.0)
                .open(&mut open)
                .title_bar(false) // Disable default system title bar for uniform styling
                .frame(
                    egui::Frame::window(&ctx.global_style())
                        .fill(theme::get_bg_window())
                        .stroke(egui::Stroke::new(
                            1.2f32,
                            egui::Color32::from_rgb(74, 85, 104),
                        )) // Bright, crisp slate border
                        .inner_margin(egui::Margin::ZERO) // Fill header completely to the borders
                        .corner_radius(8.0),
                )
                .show(ctx, |ui| {
                    // Custom Header Area
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(16, 12))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.heading(
                                    egui::RichText::new(&cfg.header)
                                        .color(ui.visuals().strong_text_color())
                                        .strong(),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let close_btn = ui.button("❌");
                                        if close_btn.clicked() {
                                            self.active_modal = None;
                                        }
                                    },
                                );
                            });
                        });

                    // Thin, subtle separator line matching normal panels
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 1.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().hline(
                        rect.left()..=rect.right(),
                        rect.center().y,
                        egui::Stroke::new(1.0f32, theme::get_stroke_border()),
                    );

                    // Modal Content Frame
                    egui::Frame::new()
                        .inner_margin(egui::Margin::same(16))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                let path_exists = if cfg.paths.len() == 1 {
                                    let raw_path = match self.active_modal {
                                        Some(ActiveModal::Delete | ActiveModal::Trash) => {
                                            self.delete_node_indices.first().map_or_else(
                                                || cfg.paths[0].clone(),
                                                |&idx| snapshot.get_full_path(idx),
                                            )
                                        }
                                        Some(
                                            ActiveModal::DeleteDuplicates
                                            | ActiveModal::TrashDuplicates
                                            | ActiveModal::HardlinkDuplicates
                                            | ActiveModal::SoftlinkDuplicates,
                                        ) => self.delete_duplicates_indices.first().map_or_else(
                                            || cfg.paths[0].clone(),
                                            |&idx| snapshot.get_full_path(idx),
                                        ),
                                        _ => cfg.paths[0].clone(),
                                    };
                                    if crate::IS_NATIVE {
                                        std::path::Path::new(&raw_path).symlink_metadata().is_ok()
                                    } else {
                                        true
                                    }
                                } else {
                                    true
                                };

                                if path_exists {
                                    ui.label(if cfg.paths.len() > 1 {
                                        t!("modal-process-multiple", { "count" => cfg.paths.len() })
                                            .into_owned()
                                    } else {
                                        t!("modal-process-single").into_owned()
                                    });

                                    ui.add_space(8.0);

                                    // Display list of selected items inside a high-contrast container
                                    let path_bg = theme::get_bg_panel();
                                    egui::Frame::new()
                                        .fill(path_bg)
                                        .stroke(egui::Stroke::new(
                                            1.0f32,
                                            theme::get_stroke_border(),
                                        ))
                                        .inner_margin(egui::Margin::same(12))
                                        .corner_radius(4.0)
                                        .show(ui, |ui| {
                                            ui.style_mut().wrap_mode =
                                                Some(egui::TextWrapMode::Wrap);
                                            ui.colored_label(
                                                ui.visuals().strong_text_color(),
                                                &cfg.paths[0],
                                            );
                                            if cfg.paths.len() > 1 {
                                                ui.add_space(4.0);
                                                egui::ScrollArea::vertical()
                                                    .max_height(150.0)
                                                    .show(ui, |ui| {
                                                        for path in &cfg.paths[1..] {
                                                            ui.small(path);
                                                        }
                                                    });
                                            }
                                        });

                                    ui.add_space(8.0);

                                    ui.horizontal(|ui| {
                                        ui.label(t!("modal-details-label"));
                                        ui.label(egui::RichText::new(&cfg.info_msg).strong());
                                    });

                                    ui.add_space(8.0);
                                    ui.separator();
                                    ui.add_space(8.0);

                                    // Warning explanation text area
                                    ui.horizontal(|ui| {
                                        ui.colored_label(cfg.warning_color, "⚠");
                                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                        ui.label(egui::RichText::new(cfg.warning_msg));
                                    });

                                    ui.add_space(12.0);

                                    // Checkbox alignment
                                    ui.checkbox(
                                        &mut self.delete_confirm_checked,
                                        cfg.checkbox_label,
                                    );
                                    ui.add_space(8.0);

                                    if matches!(
                                        self.active_modal,
                                        Some(ActiveModal::Delete | ActiveModal::Trash)
                                    ) {
                                        ui.checkbox(
                                            &mut self.remember_confirmation,
                                            t!("modal-remember-confirmation"),
                                        );
                                        ui.add_space(16.0);
                                    } else {
                                        ui.add_space(8.0);
                                    }

                                    // Action Buttons
                                    ui.horizontal(|ui| {
                                        if ui.button(t!("modal-cancel-btn")).clicked() {
                                            self.active_modal = None;
                                        }

                                        let confirm_btn = egui::Button::new(
                                            egui::RichText::new(cfg.confirm_button_text)
                                                .color(theme::COLOR_WHITE)
                                                .strong(),
                                        )
                                        .fill(cfg.border_color);

                                        let can_confirm =
                                            self.delete_confirm_checked && crate::IS_NATIVE;
                                        let confirm_res = ui.add_enabled(can_confirm, confirm_btn);
                                        let confirm_res = if crate::IS_NATIVE {
                                            confirm_res
                                        } else {
                                            confirm_res
                                                .on_disabled_hover_text(t!("web-not-available"))
                                        };
                                        if confirm_res.clicked() {
                                            match cfg.action {
                                                DeletionAction::DeleteMultiple => {
                                                    if self.remember_confirmation {
                                                        self.deletion_confirmation = false;
                                                    }
                                                    self.execute_deletion(
                                                        &self.delete_node_indices.clone(),
                                                        false,
                                                        ctx,
                                                    );
                                                    self.delete_node_indices.clear();
                                                }
                                                DeletionAction::TrashMultiple => {
                                                    if self.remember_confirmation {
                                                        self.trash_confirmation = false;
                                                    }
                                                    self.execute_deletion(
                                                        &self.delete_node_indices.clone(),
                                                        true,
                                                        ctx,
                                                    );
                                                    self.delete_node_indices.clear();
                                                }
                                                DeletionAction::DeleteDuplicates => {
                                                    self.execute_deletion(
                                                        &self.delete_duplicates_indices.clone(),
                                                        false,
                                                        ctx,
                                                    );
                                                    self.delete_duplicates_indices.clear();
                                                }
                                                DeletionAction::TrashDuplicates => {
                                                    self.execute_deletion(
                                                        &self.delete_duplicates_indices.clone(),
                                                        true,
                                                        ctx,
                                                    );
                                                    self.delete_duplicates_indices.clear();
                                                }
                                                DeletionAction::HardlinkDuplicates => {
                                                    self.execute_hardlinking(
                                                        &self.delete_duplicates_indices.clone(),
                                                        ctx,
                                                    );
                                                    self.delete_duplicates_indices.clear();
                                                }
                                                DeletionAction::SoftlinkDuplicates => {
                                                    self.execute_softlinking(
                                                        &self.delete_duplicates_indices.clone(),
                                                        ctx,
                                                    );
                                                    self.delete_duplicates_indices.clear();
                                                }
                                            }
                                        }
                                    });
                                } else {
                                    ui.heading(
                                        egui::RichText::new(t!("modal-path-not-exist-title"))
                                            .color(theme::get_deletion_warning())
                                            .strong(),
                                    );
                                    ui.separator();
                                    ui.label(t!("modal-path-not-exist-msg"));
                                    ui.colored_label(
                                        ui.visuals().strong_text_color(),
                                        &cfg.paths[0],
                                    );
                                    ui.add_space(16.0);
                                    if ui.button(t!("modal-close-btn")).clicked() {
                                        self.active_modal = None;
                                    }
                                }
                            });
                        });
                });
            if !open {
                self.active_modal = None;
            }
        }

        // Render the Docker resource deletion confirmation modal
        // (images, containers, and volumes share this one render path, with
        // per-kind wording resolved from the targets' resource kind; several
        // selected resources get the plural layout with a capped name list).
        let docker_delete = match &self.active_modal {
            Some(ActiveModal::DockerDeleteResource { targets }) => Some(targets.clone()),
            _ => None,
        };
        // Defensive: an empty batch should never be queued.
        if docker_delete.as_ref().is_some_and(Vec::is_empty) {
            self.active_modal = None;
        }
        let docker_delete = docker_delete.filter(|targets| !targets.is_empty());
        if let Some(targets) = docker_delete {
            let first = &targets[0];
            let kind = first.kind;
            let multi = targets.len() > 1;
            let title = t!(if multi {
                kind.title_multi_key()
            } else {
                kind.title_key()
            });
            let size_str = prettier_bytes::ByteFormatter::new()
                .format(targets.iter().map(|target| target.size_bytes).sum::<u64>())
                .to_string();
            let extra_str = prettier_bytes::ByteFormatter::new()
                .format(targets.iter().map(|target| target.extra_bytes).sum::<u64>())
                .to_string();
            let mut open = true;
            egui::Window::new(title.as_ref())
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .collapsible(false)
                .resizable(false)
                .default_width(520.0)
                .open(&mut open)
                .title_bar(false) // Disable default system title bar for uniform styling
                .frame(
                    egui::Frame::window(&ctx.global_style())
                        .fill(theme::get_bg_window())
                        .stroke(egui::Stroke::new(
                            1.2f32,
                            egui::Color32::from_rgb(74, 85, 104),
                        ))
                        .inner_margin(egui::Margin::ZERO)
                        .corner_radius(8.0),
                )
                .show(ctx, |ui| {
                    // Custom Header Area
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(16, 12))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.heading(
                                    egui::RichText::new(title.as_ref())
                                        .color(ui.visuals().strong_text_color())
                                        .strong(),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let close_btn = ui.button("❌");
                                        if close_btn.clicked() {
                                            self.active_modal = None;
                                        }
                                    },
                                );
                            });
                        });

                    // Thin, subtle separator line matching normal panels
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 1.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().hline(
                        rect.left()..=rect.right(),
                        rect.center().y,
                        egui::Stroke::new(1.0f32, theme::get_stroke_border()),
                    );

                    // Modal Content Frame
                    egui::Frame::new()
                        .inner_margin(egui::Margin::same(16))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                if multi {
                                    ui.label(t!(kind.confirm_multi_key(), {
                                        "count" => targets.len(),
                                        "size" => size_str.as_str(),
                                        "extra" => extra_str.as_str()
                                    }));
                                    // Capped name list of everything the
                                    // batch will remove.
                                    let names: Vec<String> =
                                        targets.iter().map(|target| target.name.clone()).collect();
                                    let (head, more) = super::docker::modal_name_head(&names);
                                    egui::Frame::new()
                                        .fill(theme::get_bg_panel())
                                        .stroke(egui::Stroke::new(1.0, theme::get_stroke_border()))
                                        .inner_margin(egui::Margin::same(12))
                                        .corner_radius(4.0)
                                        .show(ui, |ui| {
                                            for name in head {
                                                ui.small(name);
                                            }
                                            if more > 0 {
                                                ui.small(t!("docker-delete-more", {
                                                    "count" => more
                                                }));
                                            }
                                        });
                                } else {
                                    ui.label(t!(kind.confirm_key(), {
                                        "name" => first.name.as_str(),
                                        "size" => size_str.as_str(),
                                        "extra" => extra_str.as_str()
                                    }));
                                }

                                ui.add_space(8.0);
                                ui.separator();
                                ui.add_space(8.0);

                                // Per-kind warning: what the daemon does and
                                // what survives.
                                ui.horizontal(|ui| {
                                    ui.colored_label(theme::get_deletion_warning(), "⚠");
                                    ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                    ui.label(t!(kind.warning_key()));
                                });

                                ui.add_space(12.0);

                                // Force flag: the remedy for 409 "in use" errors.
                                ui.checkbox(
                                    &mut self.docker_view.delete_force,
                                    t!("docker-delete-force"),
                                )
                                .on_hover_text(t!(kind.force_hover_key()));

                                ui.add_space(16.0);

                                // Action Buttons
                                ui.horizontal(|ui| {
                                    if ui.button(t!("modal-cancel-btn")).clicked() {
                                        self.active_modal = None;
                                    }

                                    let confirm_btn = egui::Button::new(
                                        egui::RichText::new(t!("modal-delete-confirm"))
                                            .color(theme::COLOR_WHITE)
                                            .strong(),
                                    )
                                    .fill(theme::get_deletion_border());

                                    let confirm_res = ui.add_enabled(crate::IS_NATIVE, confirm_btn);
                                    let confirm_res = if crate::IS_NATIVE {
                                        confirm_res
                                    } else {
                                        confirm_res.on_disabled_hover_text(t!("web-not-available"))
                                    };
                                    if confirm_res.clicked() {
                                        self.start_docker_resource_deletion(
                                            targets.clone(),
                                            self.docker_view.delete_force,
                                            ctx,
                                        );
                                        self.active_modal = None;
                                    }
                                });
                            });
                        });
                });
            if !open {
                self.active_modal = None;
            }
        }

        // Render the Admin Access Recommendation Modal
        if self.active_modal == Some(ActiveModal::AdminWarning) {
            let mut open = true;
            egui::Window::new(t!("modal-elevation-title"))
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .title_bar(false) // Disable default system title bar to match custom styles
                .frame(
                    egui::Frame::window(&ctx.global_style())
                        .fill(theme::get_bg_window())
                        .stroke(egui::Stroke::new(
                            1.2f32,
                            egui::Color32::from_rgb(74, 85, 104),
                        ))
                        .inner_margin(egui::Margin::ZERO)
                        .corner_radius(8.0),
                )
                .show(ctx, |ui| {
                    // Header Area
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(16, 12))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.heading(
                                    egui::RichText::new(t!("modal-elevation-title"))
                                        .color(ui.visuals().strong_text_color())
                                        .strong(),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let close_btn = ui.button("❌");
                                        if close_btn.clicked() {
                                            self.active_modal = None;
                                        }
                                    },
                                );
                            });
                        });

                    // Separator line
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 1.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().hline(
                        rect.left()..=rect.right(),
                        rect.center().y,
                        egui::Stroke::new(1.0f32, theme::get_stroke_border()),
                    );

                    // Content Area
                    egui::Frame::new()
                        .inner_margin(egui::Margin::same(16))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                ui.label(t!("modal-elevation-desc"));
                                ui.add_space(10.0);

                                // Warning highlight box
                                egui::Frame::new()
                                    .fill(theme::get_bg_panel())
                                    .stroke(egui::Stroke::new(1.0f32, theme::get_stroke_border()))
                                    .inner_margin(egui::Margin::same(12))
                                    .corner_radius(4.0)
                                    .show(ui, |ui| {
                                        ui.set_min_width(ui.available_width());
                                        ui.horizontal(|ui| {
                                            ui.colored_label(theme::get_warning_red(), "⚡");
                                            ui.vertical(|ui| {
                                                ui.strong(t!("modal-elevation-mft-disabled"));
                                                ui.small(t!("modal-elevation-mft-desc"));
                                            });
                                        });
                                    });

                                ui.add_space(12.0);
                                ui.label(t!("modal-elevation-relaunch-prompt"));
                                ui.add_space(16.0);

                                // Modal actions footer
                                ui.horizontal(|ui| {
                                    if ui.button(t!("modal-elevation-continue-std")).clicked() {
                                        self.active_modal = None;
                                    }

                                    let relaunch_btn = egui::Button::new(
                                        egui::RichText::new(t!("modal-elevation-relaunch-btn"))
                                            .color(theme::COLOR_WHITE)
                                            .strong(),
                                    )
                                    .fill(theme::get_button_orange());

                                    if ui.add(relaunch_btn).clicked() {
                                        #[cfg(target_os = "windows")]
                                        {
                                            let _ = cli_or_gui::relaunch_as_elevated();
                                        }
                                    }
                                });
                            });
                        });
                });
            if !open {
                self.active_modal = None;
            }
        }

        // Render Processing Modal
        if let Some(ActiveModal::Processing(ref msg)) = self.active_modal {
            let mut open = true;
            egui::Window::new(t!("modal-processing-title"))
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .collapsible(false)
                .resizable(false)
                .default_width(320.0)
                .open(&mut open)
                .title_bar(false)
                .frame(
                    egui::Frame::window(&ctx.global_style())
                        .fill(theme::get_bg_window())
                        .stroke(egui::Stroke::new(
                            1.2f32,
                            egui::Color32::from_rgb(74, 85, 104),
                        ))
                        .inner_margin(egui::Margin::same(24))
                        .corner_radius(8.0),
                )
                .show(ctx, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.add_space(8.0);
                        ui.spinner();
                        ui.add_space(16.0);
                        ui.heading(msg);
                        ui.add_space(8.0);
                    });
                });
        }

        // Render Help -> About Modal Popup
        if self.active_modal == Some(ActiveModal::About) {
            let mut open = true;
            egui::Window::new(t!("modal-about-title"))
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .title_bar(false) // Disable default system title bar
                .frame(
                    egui::Frame::window(&ctx.global_style())
                        .fill(theme::get_bg_window())
                        .stroke(egui::Stroke::new(
                            1.2f32,
                            egui::Color32::from_rgb(74, 85, 104),
                        )) // Matching bright slate border
                        .inner_margin(egui::Margin::ZERO)
                        .corner_radius(8.0),
                )
                .show(ctx, |ui| {
                    // Custom Header Area
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(16, 12))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.heading(
                                    egui::RichText::new(t!("modal-about-title"))
                                        .color(ui.visuals().strong_text_color())
                                        .strong(),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let close_btn = ui.button("❌");
                                        if close_btn.clicked() {
                                            self.active_modal = None;
                                        }
                                    },
                                );
                            });
                        });

                    // Thin, subtle separator line
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 1.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().hline(
                        rect.left()..=rect.right(),
                        rect.center().y,
                        egui::Stroke::new(1.0f32, theme::get_stroke_border()),
                    );

                    // Content Area
                    egui::Frame::new()
                        .inner_margin(egui::Margin::same(16))
                        .show(ui, |ui| {
                            ui.vertical_centered(|ui| {
                                ui.add(
                                    egui::Image::new(super::logo_image()).max_height(96.0),
                                );
                                ui.add_space(10.0);

                                ui.label(
                                    egui::RichText::new(t!("modal-about-version", {
                                        "version" => env!("CARGO_PKG_VERSION")
                                    }))
                                    .strong()
                                    .color(ui.visuals().strong_text_color()),
                                );
                                #[cfg(all(feature = "online", not(target_family = "wasm")))]
                                {
                                    ui.add_space(4.0);
                                    self.draw_update_check_ui(ui);
                                }
                                #[cfg(all(feature = "online", target_family = "wasm"))]
                                if !crate::HIDE_NA_UI {
                                    ui.add_space(4.0);
                                    let res = ui.add_enabled(
                                        false,
                                        egui::Button::new("🔍 Check for Updates"),
                                    );
                                    res.on_disabled_hover_text(t!("web-not-available"));
                                }
                                ui.add_space(8.0);
                                ui.separator();
                                ui.add_space(8.0);

                                ui.label(egui::RichText::new(t!("modal-about-author")));
                                ui.add_space(6.0);
                                if ui.button(t!("modal-about-license-btn")).clicked() {
                                    self.selected_license_tab = LicenseTab::Edirstat;
                                    self.show_licenses = true;
                                }
                                ui.add_space(10.0);

                                let info_bg = theme::get_bg_panel();
                                egui::Frame::new()
                                    .fill(info_bg)
                                    .stroke(egui::Stroke::new(1.0f32, theme::get_stroke_border()))
                                    .inner_margin(egui::Margin::same(12))
                                    .corner_radius(4.0)
                                    .show(ui, |ui| {
                                        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
                                        ui.label(t!("modal-about-desc1"));
                                        ui.add_space(6.0);
                                        ui.label(t!("modal-about-desc2"));
                                        ui.add_space(6.0);
                                        ui.label(t!("modal-about-desc3"));
                                    });

                                ui.add_space(16.0);

                                ui.with_layout(
                                    egui::Layout::left_to_right(egui::Align::Center)
                                        .with_main_align(egui::Align::Center),
                                    |ui| {
                                        if ui.button(t!("modal-about-licenses-btn")).clicked() {
                                            self.selected_license_tab = LicenseTab::ThirdParty;
                                            self.show_licenses = true;
                                        }
                                        ui.add_space(8.0);
                                        ui.hyperlink_to("edirstat.com", "https://edirstat.com");
                                        ui.add_space(8.0);
                                        ui.hyperlink_to(
                                            t!("modal-about-privacy"),
                                            "https://raw.githubusercontent.com/xangelix/edirstat/main/PRIVACY.md",
                                        );
                                    },
                                );
                            });
                        });
                });
            if !open {
                self.active_modal = None;
            }
        }

        // Render "How Deduplication Works" Modal
        if self.active_modal == Some(ActiveModal::HowItWorks) {
            let mut open = true;
            egui::Window::new(t!("modal-how-dedup-title"))
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .title_bar(false) // Disable default system title bar
                .frame(
                    egui::Frame::window(&ctx.global_style())
                        .fill(theme::get_bg_window())
                        .stroke(egui::Stroke::new(
                            1.2f32,
                            egui::Color32::from_rgb(74, 85, 104),
                        ))
                        .inner_margin(egui::Margin::ZERO)
                        .corner_radius(8.0),
                )
                .show(ctx, |ui| {
                    // Custom Header Area
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(16, 12))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.heading(
                                    egui::RichText::new(t!("modal-how-dedup-title"))
                                        .color(ui.visuals().strong_text_color())
                                        .strong(),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let close_btn = ui.button("❌");
                                        if close_btn.clicked() {
                                            self.active_modal = None;
                                        }
                                    },
                                );
                            });
                        });

                    // Thin, subtle separator line
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 1.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().hline(
                        rect.left()..=rect.right(),
                        rect.center().y,
                        egui::Stroke::new(1.0f32, theme::get_stroke_border()),
                    );

                    // Content Area
                    egui::Frame::new()
                        .inner_margin(egui::Margin::same(16))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                egui::ScrollArea::vertical()
                                    .max_height(450.0)
                                    .auto_shrink([false, true]) // Lock scrollbar against the right edge
                                    .scroll_bar_visibility(
                                        egui::scroll_area::ScrollBarVisibility::AlwaysVisible,
                                    )
                                    .content_margin(egui::Margin {
                                        left: 0,
                                        right: 14, // Clean separation padding before the scrollbar
                                        top: 0,
                                        bottom: 0,
                                    })
                                    .show(ui, |ui| {
                                        ui.vertical(|ui| {
                                            ui.style_mut().wrap_mode =
                                                Some(egui::TextWrapMode::Wrap);

                                            ui.label(t!("modal-how-dedup-desc1"));
                                            ui.add_space(10.0);

                                            ui.strong(t!("modal-how-dedup-pipeline-title"));
                                            ui.add_space(6.0);

                                            let steps = [
                                                (
                                                    t!("modal-how-dedup-step1-title"),
                                                    t!("modal-how-dedup-step1-desc"),
                                                ),
                                                (
                                                    t!("modal-how-dedup-step2-title"),
                                                    t!("modal-how-dedup-step2-desc"),
                                                ),
                                                (
                                                    t!("modal-how-dedup-step3-title"),
                                                    t!("modal-how-dedup-step3-desc"),
                                                ),
                                                (
                                                    t!("modal-how-dedup-step4-title"),
                                                    t!("modal-how-dedup-step4-desc"),
                                                ),
                                                (
                                                    t!("modal-how-dedup-step5-title"),
                                                    t!("modal-how-dedup-step5-desc"),
                                                ),
                                                (
                                                    t!("modal-how-dedup-step6-title"),
                                                    t!("modal-how-dedup-step6-desc"),
                                                ),
                                                (
                                                    t!("modal-how-dedup-step7-title"),
                                                    t!("modal-how-dedup-step7-desc"),
                                                ),
                                            ];

                                            for (title, desc) in steps {
                                                egui::Frame::new()
                                                    .fill(theme::get_bg_panel())
                                                    .stroke(egui::Stroke::new(
                                                        1.0f32,
                                                        theme::get_stroke_border(),
                                                    ))
                                                    .inner_margin(egui::Margin::same(10))
                                                    .corner_radius(4.0)
                                                    .show(ui, |ui| {
                                                        // Stretch step frame to align perfectly with content bounds
                                                        ui.set_min_width(ui.available_width());
                                                        ui.style_mut().wrap_mode =
                                                            Some(egui::TextWrapMode::Wrap);
                                                        ui.strong(title);
                                                        ui.add_space(2.0);
                                                        ui.small(desc);
                                                    });
                                                ui.add_space(6.0);
                                            }

                                            ui.add_space(10.0);
                                            ui.strong(t!("modal-how-dedup-why-title"));
                                            ui.add_space(4.0);
                                            ui.label(t!("modal-how-dedup-why-desc1"));
                                        });
                                    });

                                ui.add_space(16.0);
                                ui.vertical_centered(|ui| {
                                    if ui.button(t!("modal-close-btn")).clicked() {
                                        self.active_modal = None;
                                    }
                                });
                            });
                        });
                });
            if !open {
                self.active_modal = None;
            }
        }

        if self.show_licenses {
            let mut open = true;
            egui::Window::new(t!("modal-licenses-title"))
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .collapsible(false)
                .resizable(true)
                .default_width(650.0)
                .default_height(500.0)
                .open(&mut open)
                .title_bar(false)
                .frame(
                    egui::Frame::window(&ctx.global_style())
                        .fill(theme::get_bg_window())
                        .stroke(egui::Stroke::new(
                            1.2f32,
                            egui::Color32::from_rgb(74, 85, 104),
                        ))
                        .inner_margin(egui::Margin::ZERO)
                        .corner_radius(8.0),
                )
                .show(ctx, |ui| {
                    // Custom Header Area
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(16, 12))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.heading(
                                    egui::RichText::new(t!("modal-licenses-title"))
                                        .color(ui.visuals().strong_text_color())
                                        .strong(),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let close_btn = ui.button("❌");
                                        if close_btn.clicked() {
                                            self.show_licenses = false;
                                        }
                                    },
                                );
                            });
                        });

                    // Thin, subtle separator line matching normal panels
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 1.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().hline(
                        rect.left()..=rect.right(),
                        rect.center().y,
                        egui::Stroke::new(1.0f32, theme::get_stroke_border()),
                    );

                    // Modal Content Frame
                    egui::Frame::new()
                        .inner_margin(egui::Margin::same(16))
                        .show(ui, |ui| {
                            ui.vertical(|ui| {
                                // License Tab Bar
                                ui.horizontal(|ui| {
                                    ui.selectable_value(
                                        &mut self.selected_license_tab,
                                        LicenseTab::Edirstat,
                                        egui::RichText::new(t!("modal-licenses-tab-app")).strong(),
                                    );
                                    ui.selectable_value(
                                        &mut self.selected_license_tab,
                                        LicenseTab::ThirdParty,
                                        egui::RichText::new(t!("modal-licenses-tab-deps")).strong(),
                                    );
                                });
                                ui.add_space(8.0);
                                ui.separator();
                                ui.add_space(8.0);

                                match self.selected_license_tab {
                                    LicenseTab::Edirstat => {
                                        ui.label(t!("modal-licenses-app-desc"));
                                        ui.add_space(8.0);

                                        let mut license_text = EDIRSTAT_LICENSE.to_string();
                                        egui::ScrollArea::vertical().max_height(350.0).show(
                                            ui,
                                            |ui| {
                                                ui.add(
                                                    egui::TextEdit::multiline(&mut license_text)
                                                        .font(egui::TextStyle::Monospace)
                                                        .desired_width(f32::INFINITY)
                                                        .desired_rows(18)
                                                        .interactive(true),
                                                );
                                            },
                                        );

                                        ui.add_space(16.0);
                                        ui.horizontal(|ui| {
                                            if ui.button(t!("modal-licenses-copy-btn")).clicked() {
                                                ui.ctx().copy_text(EDIRSTAT_LICENSE.to_string());
                                            }
                                            ui.add_space(8.0);
                                            if ui.button(t!("modal-close-btn")).clicked() {
                                                self.show_licenses = false;
                                            }
                                        });
                                    }
                                    LicenseTab::ThirdParty => {
                                        ui.label(t!("modal-licenses-desc"));
                                        ui.add_space(8.0);

                                        let mut licenses_text = {
                                            #[cfg(target_os = "linux")]
                                            let bytes = include_packed::include_packed!(
                                                "assets/licenses/linux.md"
                                            );
                                            #[cfg(target_os = "windows")]
                                            let bytes = include_packed::include_packed!(
                                                "assets/licenses/windows.md"
                                            );
                                            #[cfg(target_os = "macos")]
                                            let bytes = include_packed::include_packed!(
                                                "assets/licenses/macos.md"
                                            );
                                            #[cfg(target_family = "wasm")]
                                            let bytes = include_packed::include_packed!(
                                                "assets/licenses/web.md"
                                            );
                                            #[cfg(not(any(
                                                target_os = "linux",
                                                target_os = "windows",
                                                target_os = "macos",
                                                target_family = "wasm"
                                            )))]
                                            let bytes = include_packed::include_packed!(
                                                "assets/licenses/linux.md"
                                            );

                                            String::from_utf8(bytes).unwrap_or_default()
                                        };

                                        egui::ScrollArea::vertical().max_height(350.0).show(
                                            ui,
                                            |ui| {
                                                ui.add(
                                                    egui::TextEdit::multiline(&mut licenses_text)
                                                        .font(egui::TextStyle::Monospace)
                                                        .desired_width(f32::INFINITY)
                                                        .desired_rows(18)
                                                        .interactive(true),
                                                );
                                            },
                                        );

                                        ui.add_space(16.0);
                                        ui.horizontal(|ui| {
                                            if ui
                                                .button(t!("modal-licenses-copy-all-btn"))
                                                .clicked()
                                            {
                                                ui.ctx().copy_text(licenses_text);
                                            }
                                            ui.add_space(8.0);
                                            if ui.button(t!("modal-close-btn")).clicked() {
                                                self.show_licenses = false;
                                            }
                                        });
                                    }
                                }
                            });
                        });
                });
            if !open {
                self.show_licenses = false;
            }
        }

        if self.active_modal == Some(ActiveModal::ScanOptions) {
            if self.paste_requested > 0 {
                self.paste_requested -= 1;
                let pasted_text = ctx.input(|i| {
                    i.events.iter().find_map(|e| {
                        if let egui::Event::Paste(text) = e {
                            Some(text.clone())
                        } else {
                            None
                        }
                    })
                });
                if let Some(text) = pasted_text {
                    self.scan_path_input = text;
                    self.paste_requested = 0;
                }
            }

            let mut open = true;
            egui::Window::new(t!("modal-scan-options-title"))
                .anchor(egui::Align2::CENTER_CENTER, egui::vec2(0.0, 0.0))
                .collapsible(false)
                .resizable(false)
                .default_width(600.0)
                .open(&mut open)
                .title_bar(false) // Disable default system title bar
                .frame(
                    egui::Frame::window(&ctx.global_style())
                        .fill(theme::get_bg_window())
                        .stroke(egui::Stroke::new(
                            1.2f32,
                            egui::Color32::from_rgb(74, 85, 104),
                        )) // Bright slate border
                        .inner_margin(egui::Margin::ZERO)
                        .corner_radius(10.0),
                )
                .show(ctx, |ui| {
                    // Custom Header Area (uses standard window background)
                    egui::Frame::new()
                        .inner_margin(egui::Margin::symmetric(20, 14))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.heading(
                                    egui::RichText::new(t!("modal-scan-options-header"))
                                        .color(ui.visuals().strong_text_color())
                                        .strong(),
                                );
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        let close_btn = ui.button("❌");
                                        if close_btn.clicked() {
                                            self.active_modal = None;
                                        }
                                    },
                                );
                            });
                            ui.add_space(2.0);
                            ui.label(
                                egui::RichText::new(t!("modal-scan-options-subtitle"))
                                    .size(12.0)
                                    .color(ui.visuals().weak_text_color()),
                            );
                        });

                    // Separator line
                    let (rect, _) = ui.allocate_exact_size(
                        egui::vec2(ui.available_width(), 1.0),
                        egui::Sense::hover(),
                    );
                    ui.painter().hline(
                        rect.left()..=rect.right(),
                        rect.center().y,
                        egui::Stroke::new(1.0f32, theme::get_stroke_border()),
                    );

                    // Content Area
                    egui::Frame::new()
                        .inner_margin(egui::Margin {
                            left: 20,
                            right: 20,
                            top: 10,
                            bottom: 20,
                        })
                        .show(ui, |ui| {
                            ui.set_width(580.0);
                            ui.vertical(|ui| {
                                // --- Section 1: Detected Drives & Storage Mounts ---
                                let mut force_refresh = false;

                                // Header row with right-aligned refresh button
                                ui.horizontal(|ui| {
                                    ui.label(
                                        egui::RichText::new(t!("modal-scan-options-drives-header"))
                                            .strong()
                                            .size(13.0),
                                    );

                                    ui.with_layout(
                                        egui::Layout::right_to_left(egui::Align::Center),
                                        |ui| {
                                            let refresh_btn = ui
                                                .button("🔄")
                                                .on_hover_text(t!("modal-scan-options-refresh-tooltip"));
                                            if refresh_btn.clicked() {
                                                force_refresh = true;
                                            }
                                        },
                                    );
                                });
                                ui.add_space(6.0);

                                let drives = get_detected_drives(force_refresh);
                                if !drives.is_empty() {
                                    egui::Frame::new()
                                        .fill(theme::get_bg_panel().linear_multiply(0.7))
                                        .stroke(egui::Stroke::new(1.0, theme::get_stroke_border()))
                                        .corner_radius(8.0)
                                        .inner_margin(egui::Margin::symmetric(6, 6))
                                        .show(ui, |ui| {
                                            egui::ScrollArea::vertical()
                                                .max_height(240.0)
                                                .min_scrolled_width(528.0)
                                                .auto_shrink([false, false])
                                                .show(ui, |ui| {
                                                    ui.add_space(4.0); // Top padding to prevent stroke clipping
                                                    let card_width = ui.available_width();

                                                    for drive in &drives {
                                                        let drive_path_str = drive.mount_point.to_string_lossy();
                                                        let is_selected = self.scan_path_input.trim() == drive_path_str;

                                                        let (card_rect, response) = ui.allocate_exact_size(
                                                            egui::vec2(card_width, 80.0),
                                                            egui::Sense::click(),
                                                        );

                                                        // Maintain hover state even when pointer is over child text labels
                                                        let is_hovered = ui.rect_contains_pointer(card_rect);
                                                        if is_hovered {
                                                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                                                        }

                                                        let bg_color = if is_selected {
                                                            theme::get_accent().linear_multiply(0.18)
                                                        } else if is_hovered {
                                                            ui.visuals().widgets.hovered.bg_fill
                                                        } else {
                                                            theme::get_bg_panel()
                                                        };

                                                        let stroke_color = if is_selected {
                                                            theme::get_accent()
                                                        } else if is_hovered {
                                                            ui.visuals().widgets.hovered.bg_stroke.color
                                                        } else {
                                                            theme::get_stroke_border()
                                                        };

                                                        let stroke_width = if is_selected { 1.5 } else if is_hovered { 1.2 } else { 1.0 };

                                                        // Paint card background with inside stroke to prevent edge clipping
                                                        ui.painter().rect(
                                                            card_rect,
                                                            6.0,
                                                            bg_color,
                                                            egui::Stroke::new(stroke_width, stroke_color),
                                                            egui::StrokeKind::Inside,
                                                        );

                                                        // Inner content layout
                                                        let inner_rect = card_rect.shrink2(egui::vec2(12.0, 8.0));
                                                        let mut card_ui = ui.new_child(egui::UiBuilder::new().max_rect(inner_rect));

                                                        ui.add_space(4.0);
                                                        card_ui.horizontal(|ui| {
                                                            // Large drive icon on the left
                                                            let icon = if drive.mount_point == std::path::Path::new("/") || drive_path_str == "C:\\" {
                                                                "💻"
                                                            } else if drive.is_removable {
                                                                "🔌"
                                                            } else {
                                                                "💽"
                                                            };
                                                            ui.label(egui::RichText::new(icon).size(26.0));
                                                            ui.add_space(6.0);

                                                            // Right Column containing details & storage usage bar
                                                            ui.vertical(|ui| {
                                                                ui.add_space(2.0);
                                                                // Top Row: Name on left, badges (FS & Selected) right-aligned in top right
                                                                ui.horizontal(|ui| {
                                                                    ui.label(
                                                                        egui::RichText::new(&drive.name)
                                                                            .strong()
                                                                            .size(13.0),
                                                                    );

                                                                    ui.with_layout(
                                                                        egui::Layout::right_to_left(egui::Align::Center),
                                                                        |ui| {
                                                                            if is_selected {
                                                                                ui.label(
                                                                                    egui::RichText::new(t!("modal-scan-options-selected-badge"))
                                                                                        .size(11.0)
                                                                                        .color(theme::get_duplicate_orange())
                                                                                        .strong(),
                                                                                );
                                                                            }
                                                                            if !drive.fs_type.is_empty() {
                                                                                ui.label(
                                                                                    egui::RichText::new(&drive.fs_type)
                                                                                        .size(10.5)
                                                                                        .color(theme::readable(theme::BUTTON_BLUE))
                                                                                        .strong(),
                                                                                );
                                                                            }
                                                                        },
                                                                    );
                                                                });

                                                                // Middle Row: Mount Path
                                                                ui.label(
                                                                    egui::RichText::new(drive_path_str.as_ref())
                                                                        .size(11.0)
                                                                        .color(ui.visuals().weak_text_color()),
                                                                );

                                                                ui.add_space(8.0);

                                                                // Bottom Row: Full width progress bar + Free space info
                                                                let total = drive.total_bytes;
                                                                let free = drive.available_bytes;
                                                                let used = total.saturating_sub(free);

                                                                let free_fmt = prettier_bytes::ByteFormatter::new().format(free).to_string();
                                                                let total_fmt = prettier_bytes::ByteFormatter::new().format(total).to_string();

                                                                #[allow(clippy::cast_precision_loss)]
                                                                let pct = if total > 0 {
                                                                    (used as f64 / total as f64) as f32
                                                                } else {
                                                                    0.0
                                                                };

                                                                ui.horizontal(|ui| {
                                                                    // Storage usage bar
                                                                    let bar_width = (ui.available_width() - 150.0).max(100.0);
                                                                    let bar_size = egui::vec2(bar_width, 6.0);
                                                                    let (bar_rect, _) = ui.allocate_exact_size(bar_size, egui::Sense::hover());

                                                                    // Bar background
                                                                    ui.painter().rect_filled(bar_rect, 3.0, theme::get_stroke_border());

                                                                    // Bar fill color
                                                                    let fill_color = if pct > 0.90 {
                                                                        theme::WARNING_RED
                                                                    } else if pct > 0.75 {
                                                                        theme::COLOR_DUPLICATE_ORANGE
                                                                    } else {
                                                                        theme::get_color_scan_complete()
                                                                    };

                                                                    let fill_rect = egui::Rect::from_min_size(
                                                                        bar_rect.min,
                                                                        egui::vec2(bar_rect.width() * pct, bar_rect.height()),
                                                                    );
                                                                    ui.painter().rect_filled(fill_rect, 3.0, fill_color);

                                                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                                                        ui.label(
                                                                            egui::RichText::new(t!(
                                                                                "modal-scan-options-free-of",
                                                                                {
                                                                                    "free" => free_fmt.as_str(),
                                                                                    "total" => total_fmt.as_str()
                                                                                }
                                                                            ))
                                                                            .size(10.5)
                                                                            .color(ui.visuals().text_color()),
                                                                        );
                                                                    });
                                                                });
                                                            });
                                                        });

                                                        if response.clicked() {
                                                            self.select_scan_path(std::path::Path::new(drive_path_str.as_ref()));
                                                        }
                                                    }
                                                    ui.add_space(4.0);
                                                });
                                        });

                                    ui.add_space(12.0);
                                }

                                // --- Section 2: Quick Locations ---
                                let locs = get_quick_locations();
                                if !locs.is_empty() {
                                    ui.label(
                                        egui::RichText::new(t!("modal-scan-options-quick-access"))
                                            .strong()
                                            .size(13.0),
                                    );
                                    ui.add_space(6.0);

                                    ui.horizontal_wrapped(|ui| {
                                        for loc in &locs {
                                            let loc_path_str = loc.path.to_string_lossy();
                                            let is_selected = self.scan_path_input.trim() == loc_path_str;

                                            let label = loc.display_label();
                                            let chip = if is_selected {
                                                egui::Button::new(
                                                    egui::RichText::new(label.as_ref())
                                                        .color(theme::ink_on(theme::get_accent()))
                                                        .strong(),
                                                )
                                                .fill(theme::get_accent())
                                                .corner_radius(12.0)
                                            } else {
                                                egui::Button::new(label.as_ref())
                                                    .corner_radius(12.0)
                                            };

                                            if ui.add(chip).clicked() {
                                                self.select_scan_path(&loc.path);
                                            }
                                        }
                                    });

                                    ui.add_space(14.0);
                                }

                                // --- Section 3: Custom Directory Path ---
                                ui.label(
                                    egui::RichText::new(t!("modal-scan-options-path-label"))
                                        .strong()
                                        .size(13.0),
                                    );
                                ui.add_space(6.0);

                                ui.horizontal(|ui| {
                                    // Path input field
                                    let text_edit = egui::TextEdit::singleline(&mut self.scan_path_input)
                                        .hint_text(t!("modal-scan-options-path-hint"));
                                    ui.add_sized(
                                        egui::vec2(
                                            ui.available_width() - 86.0,
                                            ui.spacing().interact_size.y + 4.0,
                                        ),
                                        text_edit,
                                    );

                                    // Clipboard paste button
                                    let clipboard_btn = ui
                                        .button("📋")
                                        .on_hover_text(t!("modal-scan-options-paste-tooltip"));
                                    if clipboard_btn.clicked() {
                                        self.paste_requested = 3;
                                        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaste);
                                    }

                                    // Browse folder button
                                    let browse_btn = ui
                                        .add_enabled(crate::IS_NATIVE, egui::Button::new("📁"))
                                        .on_disabled_hover_text(t!("web-not-available"));
                                    if browse_btn.clicked() {
                                        #[cfg(not(target_family = "wasm"))]
                                        {
                                            let mut dialog = rfd::FileDialog::new();
                                            let current_trimmed = self.scan_path_input.trim();
                                            if !current_trimmed.is_empty() {
                                                let current = std::path::Path::new(current_trimmed);
                                                if current.is_dir() {
                                                    dialog = dialog.set_directory(current);
                                                }
                                            }
                                            if let Some(path) = dialog.pick_folder() {
                                                self.scan_path_input =
                                                    path.to_string_lossy().into_owned();
                                            }
                                        }
                                    }
                                });

                                // Real-time Path Status Validation
                                ui.add_space(4.0);
                                let current_trimmed = self.scan_path_input.trim();
                                let path_obj = std::path::Path::new(current_trimmed);
                                let (is_valid, is_permission_needed) = match std::fs::metadata(path_obj) {
                                    Ok(m) => (m.is_dir(), false),
                                    Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied && crate::gui::operations::is_macos_sandbox() => {
                                        (true, true)
                                    }
                                    Err(_) => (false, false),
                                };

                                if current_trimmed.is_empty() {
                                    ui.label(
                                        egui::RichText::new(t!("modal-scan-options-hint"))
                                            .size(11.0)
                                            .color(ui.visuals().weak_text_color()),
                                    );
                                } else if is_permission_needed {
                                    ui.label(
                                        egui::RichText::new(t!("modal-scan-options-sandbox-auth"))
                                            .size(11.0)
                                            .color(theme::get_duplicate_orange())
                                            .strong(),
                                    );
                                } else if is_valid {
                                    ui.label(
                                        egui::RichText::new(t!("modal-scan-options-valid-dir"))
                                            .size(11.0)
                                            .color(theme::get_color_scan_complete())
                                            .strong(),
                                    );
                                } else if path_obj.is_file() {
                                    ui.label(
                                        egui::RichText::new(t!("modal-scan-options-points-to-file"))
                                            .size(11.0)
                                            .color(theme::get_warning_red()),
                                    );
                                } else {
                                    ui.label(
                                        egui::RichText::new(t!("modal-scan-options-dir-not-exist"))
                                            .size(11.0)
                                            .color(theme::get_duplicate_orange()),
                                    );
                                }

                                ui.add_space(10.0);
                                ui.checkbox(
                                    &mut self.same_filesystem,
                                    t!("modal-scan-options-same-filesystem"),
                                );

                                ui.add_space(16.0);
                                ui.separator();
                                ui.add_space(12.0);

                                // Footer: Scan & Cancel Buttons
                                ui.horizontal(|ui| {
                                    if ui.button(t!("modal-scan-options-cancel-btn")).clicked() {
                                        self.active_modal = None;
                                    }

                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let target_path = self.scan_path_input.trim();
                                        let can_scan = is_valid && self.scanner.is_some();
                                        let res_scan = ui
                                            .add_enabled_ui(can_scan, |ui| {
                                                let label = t!("modal-scan-options-scan-btn");
                                                super::accent_button(ui, label, egui::Vec2::ZERO)
                                            })
                                            .inner;
                                        let res_scan = if self.scanner.is_none() {
                                            res_scan.on_disabled_hover_text(t!("web-not-available"))
                                        } else {
                                            res_scan
                                        };
                                        if res_scan.clicked() {
                                            let path = std::path::PathBuf::from(target_path);
                                            if self.start_scan_with_access(path) {
                                                self.active_modal = None;
                                            }
                                        }
                                    });
                                });
                            });
                        });
                });
            if !open {
                self.active_modal = None;
            }
        }
    }

    pub(crate) fn refresh_directory_subtree(&mut self, dir_idx: u32) {
        self.refresh_directory_subtrees(&[dir_idx]);
    }

    pub(crate) fn refresh_directory_subtrees(&mut self, dir_indices: &[u32]) {
        if dir_indices.is_empty() {
            return;
        }
        // Refreshing the root replaces the whole tree: run it as a full rescan.
        if dir_indices.contains(&0) {
            self.rescan_current_root();
            return;
        }
        self.scan_start_time = Some(std::time::Instant::now());
        self.total_scan_duration = None;
        let current_snap = self.shared_state.current_snapshot.load();

        // Snapshot the currently-expanded folders as *paths* (not indices) so the
        // render loop can re-expand them after the rescan re-indexes the target
        // subtrees. See the update loop in `GuiApp` / `resolve_path_index`.
        self.pending_view_restore = Some(super::PendingViewRestore {
            from_nodes: Arc::downgrade(&current_snap.nodes),
            expanded: self.expanded_paths(&current_snap),
            zoom_path: None,
        });

        // Classify each target: re-scan directories that still exist, and prune
        // any that have been deleted/moved since the last scan.
        // (`outermost` leaves out stale indices of nodes that no longer exist.)
        let mut targets: Vec<(u32, Option<std::path::PathBuf>)> = Vec::new();
        for idx in outermost(&current_snap.nodes, dir_indices) {
            let path_str = current_snap.get_full_path(idx);
            let path = std::path::PathBuf::from(path_str);
            if path.is_dir() {
                targets.push((idx, Some(path)));
            } else {
                targets.push((idx, None));
            }
        }
        if targets.is_empty() {
            return;
        }

        let state = self.shared_state.clone();
        let traversal_stats = self.shared_state.scan_stats.clone();

        state.is_scanning.store(true, Ordering::SeqCst);

        std::thread::spawn(move || {
            let current_snap = state.current_snapshot.load();
            let mut cloned_nodes = current_snap.nodes.to_vec();
            let mut string_pool = (*current_snap.string_pool).clone();
            let mut extensions_removed = ExtensionTotals::default();
            let mut extensions_added = ExtensionTotals::default();

            for (dir_idx, path_opt) in targets {
                if dir_idx as usize >= cloned_nodes.len() {
                    continue; // snapshot changed shape between classification and clone
                }

                // 1. Collect old descendants of dir_idx
                let mut descendants = Vec::new();
                collect_descendants(&cloned_nodes, dir_idx, &mut descendants);

                let old_size = cloned_nodes[dir_idx as usize].size;
                let old_file_count = cloned_nodes[dir_idx as usize].file_count();

                // Roll back ancestors size/counts
                let mut current_parent = cloned_nodes[dir_idx as usize].parent_opt();
                while let Some(p_idx) = current_parent {
                    let p_node = &mut cloned_nodes[p_idx as usize];
                    p_node.size = p_node.size.saturating_sub(old_size);
                    p_node.set_file_count(p_node.file_count().saturating_sub(old_file_count));
                    current_parent = p_node.parent_opt();
                }

                let mut files_removed = 0;
                let mut dirs_removed = 0;
                for &idx in &descendants {
                    let node = &cloned_nodes[idx as usize];
                    if node.is_directory() {
                        dirs_removed += 1;
                    } else {
                        files_removed += 1;
                        let name = string_pool.get(node.name_id).unwrap_or("");
                        extensions_removed.add(name, node.size);
                    }
                }
                // The target directory itself goes too: a pruned one is gone for good,
                // and `walk_dir` counts a re-walked one again.
                if cloned_nodes[dir_idx as usize].is_directory() {
                    dirs_removed += 1;
                }

                traversal_stats
                    .files_scanned
                    .fetch_sub(files_removed, Ordering::SeqCst);
                traversal_stats
                    .dirs_scanned
                    .fetch_sub(dirs_removed, Ordering::SeqCst);
                traversal_stats
                    .bytes_scanned
                    .fetch_sub(old_size, Ordering::SeqCst);

                // Isolate old descendants
                for &idx in &descendants {
                    cloned_nodes[idx as usize].retire();
                }

                cloned_nodes[dir_idx as usize].size = 0;
                cloned_nodes[dir_idx as usize].set_file_count(0);

                if let Some(path) = path_opt {
                    // 2. Directory still exists: clear its children and re-walk from disk.
                    cloned_nodes[dir_idx as usize].first_child = crate::arena::NO_INDEX;

                    let first_new = cloned_nodes.len();
                    let mut last_child_map = vec![crate::arena::NO_INDEX; first_new];

                    // --- BUILD ANCESTORS FOR CYCLE DETECTION ---
                    let mut ancestors: smallvec::SmallVec<[(u64, u64); 16]> = smallvec::smallvec![];
                    for ancestor_path in path.ancestors() {
                        if let Ok(meta) = std::fs::metadata(ancestor_path) {
                            ancestors.push(crate::file_id::get_file_id(ancestor_path, &meta));
                        }
                    }
                    // Reverse so that the root ancestor is first and the target path is last
                    ancestors.reverse();

                    let mut walk_ctx = WalkCtx {
                        cloned_nodes: &mut cloned_nodes,
                        string_pool: &mut string_pool,
                        last_child_map: &mut last_child_map,
                        traversal_stats: &traversal_stats,
                        ancestors: &mut ancestors,
                        metric: crate::arena::size_metric(&current_snap.nodes),
                        blockless: edirstat_core::fs_utils::is_on_blockless_filesystem(&path),
                    };
                    walk_dir(&path, dir_idx, dir_idx, &mut walk_ctx);
                    for node in &cloned_nodes[first_new..] {
                        if !node.is_directory() {
                            let name = string_pool.get(node.name_id).unwrap_or("");
                            extensions_added.add(name, node.size);
                        }
                    }

                    // 3. Propagate the new size/counts of dir_idx to all its ancestors!
                    let new_size = cloned_nodes[dir_idx as usize].size;
                    let new_file_count = cloned_nodes[dir_idx as usize].file_count();

                    let mut current_parent = cloned_nodes[dir_idx as usize].parent_opt();
                    while let Some(p_idx) = current_parent {
                        let p_node = &mut cloned_nodes[p_idx as usize];
                        p_node.size += new_size;
                        p_node.set_file_count(p_node.file_count() + new_file_count);
                        current_parent = p_node.parent_opt();
                    }
                } else {
                    // 2. Directory was deleted: detach it from its parent's child
                    // chain and fully zero it so it no longer appears in the tree
                    // or the treemap. Ancestor sizes were already rolled back above
                    // and the new contribution is 0, so no further propagation needed.
                    unlink_child(&mut cloned_nodes, dir_idx);
                    cloned_nodes[dir_idx as usize].first_child = crate::arena::NO_INDEX;
                    cloned_nodes[dir_idx as usize].next_sibling = crate::arena::NO_INDEX;
                    cloned_nodes[dir_idx as usize].parent = crate::arena::NO_INDEX;
                }
            }

            change_extension_totals(&state, &extensions_removed, extensions_added);

            // 4. Swap snapshot (always, so generation-keyed caches rebuild even
            //    when every target was a no-op prune of an already-empty folder).
            let dir_counts = Arc::new(precompute_dir_counts(&cloned_nodes));
            let new_snapshot = FileArenaSnapshot {
                nodes: Arc::new(NodeStorage::Owned(cloned_nodes)),
                string_pool: Arc::new(string_pool),
                dir_counts,
                extensions: current_snap.extensions.clone(),
            };
            state.store_snapshot(new_snapshot);

            state.finish_scan();
        });
    }
}

#[cfg(all(feature = "online", not(target_family = "wasm")))]
impl GuiApp {
    fn draw_update_check_ui(&mut self, ui: &mut egui::Ui) {
        let check_result = self.update_checker.read_or_request(|| async {
            let client = reqwest::Client::builder()
                .user_agent("edirstat-update-checker")
                .build()
                .map_err(|e| e.to_string())?;

            let response = client
                .get("https://github.com/xangelix/edirstat/releases/latest")
                .send()
                .await
                .map_err(|e| e.to_string())?;

            let final_url = response.url();
            let tag = final_url
                .path_segments()
                .and_then(|mut segments| segments.next_back())
                .ok_or_else(|| "Invalid release URL structure".to_string())?;

            let latest_version_str = tag.trim_start_matches('v');
            let latest_version = semver::Version::parse(latest_version_str)
                .map_err(|e| format!("Failed to parse latest version '{tag}': {e}"))?;

            let current_version_str = env!("CARGO_PKG_VERSION");
            let current_version = semver::Version::parse(current_version_str).map_err(|e| {
                format!("Failed to parse current version '{current_version_str}': {e}")
            })?;

            if latest_version > current_version && latest_version.pre.is_empty() {
                Ok(Some(tag.to_string()))
            } else {
                Ok(None)
            }
        });

        match check_result {
            None => {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.small(t!("update-checking"));
                });
            }
            Some(Ok(Some(new_version))) => {
                ui.horizontal(|ui| {
                    ui.colored_label(theme::get_button_orange(), "✨");
                    ui.hyperlink_to(
                        egui::RichText::new(
                            t!("update-available", { "version" => new_version.as_str() }),
                        )
                        .color(theme::get_button_orange())
                        .strong(),
                        "https://github.com/xangelix/edirstat/releases/latest",
                    );
                });
            }
            Some(Ok(None)) => {
                ui.weak(t!("update-up-to-date"));
            }
            Some(Err(err)) => {
                ui.weak(t!("update-failed", { "error" => err.as_str() }));
            }
        }
    }
}

#[cfg(not(target_family = "wasm"))]
fn is_permission_denied_io(err: &std::io::Error) -> bool {
    err.kind() == std::io::ErrorKind::PermissionDenied
}

/// Delete a path via the OS trash facility, mapping errors to the shared
/// `(message, is_permission_denied)` form. The trash backend is native-only;
/// on wasm this path is unreachable (no trash UI) and reports a plain error.
#[cfg(not(target_family = "wasm"))]
fn delete_to_trash(path: &std::path::Path) -> Result<(), (String, bool)> {
    trash::delete(path).map_err(|e| (e.to_string(), is_permission_denied_trash(&e)))
}

/// Delete a path via the OS trash facility, mapping errors to the shared
/// `(message, is_permission_denied)` form. The trash backend is native-only;
/// on wasm this path is unreachable (no trash UI) and reports a plain error.
#[cfg(target_family = "wasm")]
#[allow(dead_code)]
fn delete_to_trash(_path: &std::path::Path) -> Result<(), (String, bool)> {
    Err(("trash is not supported in the browser".to_owned(), false))
}

#[cfg(not(target_family = "wasm"))]
fn is_permission_denied_trash(err: &trash::Error) -> bool {
    match err {
        trash::Error::CouldNotAccess { .. } => true,
        #[cfg(all(
            unix,
            not(target_os = "macos"),
            not(target_os = "ios"),
            not(target_os = "android")
        ))]
        trash::Error::FileSystem { source, .. } => {
            source.kind() == std::io::ErrorKind::PermissionDenied
        }
        trash::Error::Os { description, .. } | trash::Error::Unknown { description } => {
            let desc_lower = description.to_lowercase();
            desc_lower.contains("permission")
                || desc_lower.contains("access is denied")
                || desc_lower.contains("denied")
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::arena::{FileNode, NO_INDEX, StringPool};
    use crate::state::SharedState;

    /// Build a `root(0) -> a(1) -> b(2) -> c(3)` sibling chain under the root.
    fn three_child_chain() -> (StringPool, Vec<FileNode>) {
        let mut pool = StringPool::new();
        let r = pool.get_or_insert(b"r");
        let a = pool.get_or_insert(b"a");
        let b = pool.get_or_insert(b"b");
        let c = pool.get_or_insert(b"c");
        let mut nodes = vec![
            FileNode::new(r, None, true, false, 0, 0),
            FileNode::new(a, Some(0), true, false, 0, 0),
            FileNode::new(b, Some(0), true, false, 0, 0),
            FileNode::new(c, Some(0), true, false, 0, 0),
        ];
        nodes[0].first_child = 1;
        nodes[1].next_sibling = 2;
        nodes[2].next_sibling = 3;
        nodes[3].next_sibling = NO_INDEX;
        (pool, nodes)
    }

    #[test]
    fn test_unlink_child_middle() {
        let (_pool, mut nodes) = three_child_chain();
        assert!(unlink_child(&mut nodes, 2)); // remove b
        assert_eq!(nodes[0].first_child, 1);
        assert_eq!(nodes[1].next_sibling, 3); // a now links directly to c
        assert_eq!(nodes[3].next_sibling, NO_INDEX);
    }

    #[test]
    fn test_unlink_child_first() {
        let (_pool, mut nodes) = three_child_chain();
        assert!(unlink_child(&mut nodes, 1)); // remove a (first child)
        assert_eq!(nodes[0].first_child, 2); // b is now first
        assert_eq!(nodes[2].next_sibling, 3);
    }

    #[test]
    fn test_unlink_child_last() {
        let (_pool, mut nodes) = three_child_chain();
        assert!(unlink_child(&mut nodes, 3)); // remove c (last child)
        assert_eq!(nodes[0].first_child, 1);
        assert_eq!(nodes[1].next_sibling, 2);
        assert_eq!(nodes[2].next_sibling, NO_INDEX);
    }

    #[test]
    fn test_unlink_child_only() {
        let mut pool = StringPool::new();
        let r = pool.get_or_insert(b"r");
        let a = pool.get_or_insert(b"a");
        let mut nodes = vec![
            FileNode::new(r, None, true, false, 0, 0),
            FileNode::new(a, Some(0), true, false, 0, 0),
        ];
        nodes[0].first_child = 1;
        nodes[1].next_sibling = NO_INDEX;
        assert!(unlink_child(&mut nodes, 1));
        assert_eq!(nodes[0].first_child, NO_INDEX);
    }

    #[test]
    fn test_unlink_child_root_returns_false() {
        let (_pool, mut nodes) = three_child_chain();
        // The root has no parent, so it cannot be unlinked.
        assert!(!unlink_child(&mut nodes, 0));
    }

    #[test]
    fn test_unlink_child_out_of_bounds_returns_false() {
        let (_pool, mut nodes) = three_child_chain();
        assert!(!unlink_child(&mut nodes, 999));
    }

    /// `r/{a/{b/{x.rs 10, y.png 20}, z.rs 5}, w.rs 1}`, as a scan leaves it.
    fn app_with_nested_files() -> GuiApp {
        let mut pool = StringPool::new();
        let mut nodes = Vec::new();
        for (name, parent, size, files) in [
            ("r", None, 36, 4),
            ("a", Some(0), 35, 3),
            ("b", Some(1), 30, 2),
            ("x.rs", Some(2), 10, 0),
            ("y.png", Some(2), 20, 0),
            ("z.rs", Some(1), 5, 0),
            ("w.rs", Some(0), 1, 0),
        ] {
            let name_id = pool.get_or_insert(name.as_bytes());
            let mut node = FileNode::new(name_id, parent, files > 0, false, 1, 1);
            node.size = size;
            node.set_file_count(files);
            nodes.push(node);
        }
        for (parent, children) in [(0, [1, 6]), (1, [2, 5]), (2, [3, 4])] {
            let nodes: &mut [FileNode] = &mut nodes;
            nodes[parent].first_child = children[0];
            nodes[children[0] as usize].next_sibling = children[1];
        }

        let state = Arc::new(SharedState::new());
        state.scan_stats.files_scanned.store(4, Ordering::SeqCst);
        state.scan_stats.dirs_scanned.store(3, Ordering::SeqCst);
        state.scan_stats.bytes_scanned.store(36, Ordering::SeqCst);
        let mut totals = ExtensionTotals::default();
        for node in nodes.iter().filter(|node| !node.is_directory()) {
            totals.add(pool.get(node.name_id).unwrap_or(""), node.size);
        }
        totals.publish(&state);
        state.store_snapshot(FileArenaSnapshot {
            dir_counts: Arc::new(precompute_dir_counts(&nodes)),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            extensions: crate::extensions::ExtensionStore::default(),
        });
        GuiApp::new(state, None, None, false)
    }

    fn extension_stats(app: &GuiApp) -> Vec<(String, u64, u32)> {
        app.shared_state
            .extension_stats
            .load()
            .iter()
            .map(|(ext, size, files)| (ext.to_string(), *size, *files))
            .collect()
    }

    /// What a folder's row shows: its size, the files in it and the folders in it.
    fn folder(app: &GuiApp, idx: usize) -> (u64, u32, u32) {
        let snapshot = app.shared_state.current_snapshot.load();
        let node = &snapshot.nodes[idx];
        (node.size, node.file_count(), snapshot.dir_counts[idx])
    }

    #[test]
    fn a_deleted_folder_leaves_every_count() {
        let mut app = app_with_nested_files();
        assert_eq!(folder(&app, 0), (36, 4, 2));

        app.remove_nodes_from_snapshot(&[2]); // b, with x.rs and y.png in it
        assert_eq!(folder(&app, 0), (6, 2, 1));
        assert_eq!(folder(&app, 1), (5, 1, 0));
        assert_eq!(extension_stats(&app), [("rs".to_owned(), 6, 2)]);
        let stats = &app.shared_state.scan_stats;
        assert_eq!(stats.files_scanned.load(Ordering::SeqCst), 2);
        assert_eq!(stats.dirs_scanned.load(Ordering::SeqCst), 2);
        assert_eq!(stats.bytes_scanned.load(Ordering::SeqCst), 6);

        // Charts go through all nodes
        let snapshot = app.shared_state.current_snapshot.load();
        let files = snapshot.nodes.iter().filter(|node| !node.is_directory());
        assert_eq!(files.map(|node| node.size).collect::<Vec<_>>(), [5, 1]);
    }

    /// What was deleted keeps its slot in memory, but has no place in the file.
    #[test]
    fn a_snapshot_saved_after_a_delete_can_be_loaded() -> Result<(), crate::EdirstatError> {
        let mut app = app_with_nested_files();
        app.remove_nodes_from_snapshot(&[2]);
        let snapshot = app.shared_state.current_snapshot.load();
        let bytes =
            crate::snapshot::save_snapshot_to_bytes(&snapshot.nodes, &snapshot.string_pool, false)?;
        let (arena, _) = crate::snapshot::load_snapshot_from_bytes(&bytes)?;
        assert_eq!(arena.nodes().len(), 4);
        assert_eq!(arena.nodes()[0].size, 6);
        Ok(())
    }

    /// Switching between the space on disk and the length changes every sum, and back again.
    #[test]
    fn the_other_size_counts_once_it_is_chosen() {
        let mut app = app_with_nested_files();
        let mut snapshot = (**app.shared_state.current_snapshot.load()).clone();
        let mut nodes = snapshot.nodes.to_vec();
        nodes[3].set_sizes(10, 4096, SizeMetric::Logical); // x.rs
        nodes[4].set_sizes(20, 0, SizeMetric::Logical); // y.png, only in the cloud
        snapshot.nodes = Arc::new(NodeStorage::Owned(nodes));
        app.shared_state.store_snapshot(snapshot);
        app.remove_nodes_from_snapshot(&[6]); // w.rs, whose slot must not count

        let rs = |size| ("rs".to_owned(), size, 2);
        let png = |size| ("png".to_owned(), size, 1);
        for _ in 0..2 {
            app.size_metric = SizeMetric::OnDisk;
            app.apply_size_metric();
            assert_eq!(folder(&app, 0), (4101, 3, 2));
            assert_eq!(folder(&app, 2), (4096, 2, 0));
            assert_eq!(extension_stats(&app), [rs(4101), png(0)]);
            let bytes = &app.shared_state.scan_stats.bytes_scanned;
            assert_eq!(bytes.load(Ordering::SeqCst), 4101);

            app.size_metric = SizeMetric::Logical;
            app.apply_size_metric();
            assert_eq!(folder(&app, 0), (35, 3, 2));
            assert_eq!(extension_stats(&app), [png(20), rs(15)]);
        }
    }

    #[test]
    fn a_selection_inside_another_is_deleted_once() {
        let mut app = app_with_nested_files();
        app.remove_nodes_from_snapshot(&[3, 2, 2, 1]); // x.rs in b in a
        assert_eq!(folder(&app, 0), (1, 1, 0));
        assert_eq!(extension_stats(&app), [("rs".to_owned(), 1, 1)]);
        let bytes = &app.shared_state.scan_stats.bytes_scanned;
        assert_eq!(bytes.load(Ordering::SeqCst), 1);
    }

    /// Records what it is asked to scan.
    #[derive(Default)]
    struct Recorder(parking_lot::Mutex<Vec<std::path::PathBuf>>);

    impl crate::ScanController for Recorder {
        fn start_scan(&self, path: std::path::PathBuf, _same_filesystem: bool) {
            self.0.lock().push(path);
        }

        fn num_threads(&self) -> usize {
            1
        }
    }

    /// Runs one frame of `draw`, and then what it asked the app for.
    fn frame(app: &mut GuiApp, draw: impl FnOnce(&mut GuiApp, &FileArenaSnapshot)) {
        let ctx = egui::Context::default();
        let snapshot = app.shared_state.current_snapshot.load_full();
        draw(app, &snapshot);
        app.process_commands(&ctx, &snapshot);
    }

    #[test]
    fn a_folder_is_scanned_on_its_own() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::current_dir()?
            .join("target")
            .join("test_scan_folder");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("a").join("b"))?;

        let mut app = app_with_nested_files();
        let mut snapshot = (**app.shared_state.current_snapshot.load()).clone();
        let mut pool = (*snapshot.string_pool).clone();
        let mut nodes = snapshot.nodes.to_vec();
        nodes[0].name_id = pool.get_or_insert(dir.to_string_lossy().as_bytes());
        snapshot.nodes = Arc::new(NodeStorage::Owned(nodes));
        snapshot.string_pool = Arc::new(pool);
        app.shared_state.store_snapshot(snapshot);

        // Offered for one folder below the root, where scanning is possible
        let offered = |app: &mut GuiApp, rows: &[u32]| {
            app.table_state.selected_rows = rows.iter().copied().collect();
            app.folder_to_scan(&app.shared_state.current_snapshot.load_full())
        };
        assert_eq!(offered(&mut app, &[2]), None, "a snapshot viewer");
        let scanner = Arc::new(Recorder::default());
        app.scanner = Some(scanner.clone());
        assert_eq!(offered(&mut app, &[2]), Some(2));
        assert_eq!(offered(&mut app, &[0]), None, "the root");
        assert_eq!(offered(&mut app, &[3]), None, "a file");
        assert_eq!(offered(&mut app, &[1, 2]), None, "two");
        assert_eq!(offered(&mut app, &[]), None);

        // Not while another scan runs
        app.shared_state.is_scanning.store(true, Ordering::SeqCst);
        frame(&mut app, |app, snapshot| {
            app.request_folder_scan(snapshot, 2);
        });
        assert!(scanner.0.lock().is_empty());
        app.shared_state.is_scanning.store(false, Ordering::SeqCst);

        app.zoom_path = Some("zoomed".to_owned());
        frame(&mut app, |app, snapshot| {
            app.request_folder_scan(snapshot, 2);
        });
        let b = dir.join("a").join("b").canonicalize()?;
        assert_eq!(scanner.0.lock().as_slice(), std::slice::from_ref(&b));
        assert_eq!(app.current_scan_path(), Some(b.as_path()));
        assert_eq!(app.zoom_path, None);

        // Gone meanwhile: what is shown stays
        std::fs::remove_dir_all(dir.join("a"))?;
        frame(&mut app, |app, snapshot| {
            app.request_folder_scan(snapshot, 1);
        });
        assert_eq!(scanner.0.lock().len(), 1);
        assert_eq!(app.current_scan_path(), Some(b.as_path()));
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn deleting_a_folder_takes_its_duplicates_off_the_list() {
        let app = app_with_nested_files();
        let snapshot = app.shared_state.current_snapshot.load();
        let gone = with_descendants(&snapshot.nodes, &[2]);
        assert_eq!(gone, std::collections::HashSet::from([2, 3, 4]));

        let group = |nodes: &[u32]| crate::stats::deduplicator::DuplicateGroup {
            size: 10,
            nodes: nodes.to_vec(),
            file_ids: nodes.iter().map(|&idx| (1, u64::from(idx))).collect(),
        };
        let mut results = crate::stats::deduplicator::DeduplicationResults {
            groups: vec![group(&[3, 4, 5, 6]), group(&[4, 5])],
            flat_rows: Vec::new(),
            finished_in: None,
        };
        assert_eq!(results.summary(), None, "still searching");
        results.finished_in = Some(std::time::Duration::from_secs(1));
        let summary = results.summary().unwrap_or_default();
        assert!(summary.contains('2') && summary.contains("40"), "{summary}");

        results.remove_nodes(&gone, &snapshot);
        assert_eq!(results.groups, [group(&[5, 6])]);
        assert_eq!(results.flat_rows.len(), 2);
        let summary = results.summary().unwrap_or_default();
        assert!(summary.contains('1') && summary.contains("10"), "{summary}");
    }

    #[test]
    fn a_refreshed_folder_updates_the_extensions() -> Result<(), Box<dyn std::error::Error>> {
        let dir = std::env::current_dir()?
            .join("target")
            .join("test_refresh_extensions");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("a").join("b"))?;
        std::fs::write(dir.join("a").join("new.toml"), b"123")?;
        std::fs::write(dir.join("a").join("b").join("x.rs"), b"12")?;

        let mut app = app_with_nested_files();
        let mut snapshot = (**app.shared_state.current_snapshot.load()).clone();
        let mut pool = (*snapshot.string_pool).clone();
        let mut nodes = snapshot.nodes.to_vec();
        nodes[0].name_id = pool.get_or_insert(dir.to_string_lossy().as_bytes());
        snapshot.nodes = Arc::new(NodeStorage::Owned(nodes));
        snapshot.string_pool = Arc::new(pool);
        app.shared_state.store_snapshot(snapshot);

        // With b, which is inside a, selected as well
        app.refresh_directory_subtrees(&[1, 2]);
        for _ in 0..500 {
            if !app.shared_state.is_scanning.load(Ordering::SeqCst) {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(!app.shared_state.is_scanning.load(Ordering::SeqCst));
        assert_eq!(folder(&app, 0), (6, 3, 2));
        assert_eq!(
            extension_stats(&app),
            [("rs".to_owned(), 3, 2), ("toml".to_owned(), 3, 1)]
        );
        std::fs::remove_dir_all(&dir)?;
        Ok(())
    }

    #[test]
    fn test_execute_softlinking() -> Result<(), crate::EdirstatError> {
        let temp_dir = std::env::current_dir()?
            .join("target")
            .join("test_gui_softlinking");
        let _ = std::fs::remove_dir_all(&temp_dir); // Clean old
        std::fs::create_dir_all(&temp_dir)?;

        let file1_path = temp_dir.join("file1.txt");
        let file2_path = temp_dir.join("file2.txt");

        let content = b"hello identical softlink content! hello identical softlink content!";
        std::fs::write(&file1_path, content)?;
        std::fs::write(&file2_path, content)?;

        // Build the same snapshot the scan coordinator would produce for this directory
        let mut pool = StringPool::new();
        let root_id = pool.get_or_insert(temp_dir.to_string_lossy().as_bytes());
        let f1_id = pool.get_or_insert(b"file1.txt");
        let f2_id = pool.get_or_insert(b"file2.txt");
        // Record the same timestamps a real scan would, so dedup's phase-7
        // validation against the on-disk metadata passes.
        let ts_of = |path: &std::path::Path| {
            std::fs::metadata(path).map_or((0, 0), |meta| {
                (
                    meta.modified()
                        .map_or(0, crate::time_utils::system_time_to_unix_timestamp),
                    meta.created()
                        .map_or(0, crate::time_utils::system_time_to_unix_timestamp),
                )
            })
        };
        let (m1, c1) = ts_of(&file1_path);
        let (m2, c2) = ts_of(&file2_path);
        let mut nodes = vec![
            FileNode::new(root_id, None, true, false, 0, 0),
            FileNode::new(f1_id, Some(0), false, false, m1, c1),
            FileNode::new(f2_id, Some(0), false, false, m2, c2),
        ];
        nodes[0].first_child = 1;
        nodes[1].next_sibling = 2;
        nodes[1].size = content.len() as u64;
        nodes[2].size = content.len() as u64;

        let dir_counts = crate::arena::precompute_dir_counts(&nodes);
        let shared_state = Arc::new(SharedState::new());
        shared_state.store_snapshot(FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(crate::arena::NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        });

        let snapshot = shared_state.current_snapshot.load();
        assert!(!snapshot.nodes.is_empty());

        let mut app = GuiApp::new(shared_state, None, None, false);

        // Scan duplicates using run_deduplication
        let progress = atomic_progress::Progress::new_spinner("Deduplicator");
        let config = crate::stats::deduplicator::DeduplicatorConfig {
            min_size: 1,
            ignore_system: false,
            ignore_hidden: false,
        };
        crate::stats::deduplicator::run_deduplication(
            snapshot.clone(),
            progress,
            app.deduplicator_results.clone(),
            app.deduplicator_cancel.clone(),
            config,
        );

        // Verify we found a duplicate group
        assert_eq!(app.deduplicator_results.read().groups.len(), 1);
        assert_eq!(app.deduplicator_results.read().groups[0].nodes.len(), 2);

        // We want to replace the second file (node index 2 or 1, let's find the one that is not original/first)
        let target_node_idx = {
            let results_guard = app.deduplicator_results.read();
            // The flat_rows sorted items: first is original, second is duplicate to be replaced.
            assert_eq!(results_guard.flat_rows.len(), 2);
            assert!(!results_guard.flat_rows[1].is_original);
            results_guard.flat_rows[1].node_idx
        };

        // Execute softlinking
        app.execute_softlinking(&[target_node_idx], &egui::Context::default());

        // Wait for the background task to complete and process the completed message
        let command = app.command_rx.recv().map_err(|_e| {
            crate::EdirstatError::OutOfRange("Failed to receive completed command")
        })?;

        // Put the command back into the app's channel queue and call the actual process_commands handler
        app.command_tx
            .send(command)
            .map_err(|_e| crate::EdirstatError::OutOfRange("Failed to send completed command"))?;
        app.process_commands(&egui::Context::default(), &snapshot);

        // Verify the softlink exists and points to the first file
        let target_path = snapshot.get_full_path(target_node_idx);
        let link_path = std::path::Path::new(&target_path);
        assert!(link_path.exists());
        assert!(link_path.is_symlink());

        // Verify that the softlinked node has been removed from the results
        assert_eq!(app.deduplicator_results.read().groups, Vec::new());
        assert!(app.deduplicator_results.read().flat_rows.is_empty());

        // Clean up
        let _ = std::fs::remove_dir_all(&temp_dir);
        Ok(())
    }

    #[test]
    fn test_gui_app_new_with_snapshot_file() -> Result<(), crate::EdirstatError> {
        let temp_dir = std::env::current_dir()?
            .join("target")
            .join("test_gui_app_snapshot_file");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir)?;

        let mut pool = crate::arena::StringPool::new();
        let name_root = pool.get_or_insert(b"/");
        let nodes = vec![crate::arena::FileNode::new(
            name_root, None, true, false, 0, 0,
        )];
        let test_file = temp_dir.join("test_snapshot.edst");
        crate::snapshot::save_snapshot(&nodes, &pool, &test_file, false)?; // Save as raw uncompressed

        let shared_state = Arc::new(SharedState::new());

        // Test loading snapshot file
        let mut app = GuiApp::new(shared_state.clone(), None, Some(test_file.clone()), false);
        app.process_pending_initial_path();

        let snapshot = shared_state.current_snapshot.load();
        assert!(!snapshot.nodes.is_empty());
        assert_eq!(app.current_scan_path, Some(test_file));

        // Clean up
        let _ = std::fs::remove_dir_all(&temp_dir);
        Ok(())
    }

    #[test]
    fn test_gui_root_name_clean_unc() -> Result<(), egui_table_kit::error::TableError> {
        use egui_table_kit::operations::TableProvider as _;

        let mut pool = crate::arena::StringPool::new();
        // A Windows UNC path as the root node name
        let name_root = pool.get_or_insert(b"\\\\?\\C:\\TestFolder");
        let nodes = vec![crate::arena::FileNode::new(
            name_root, None, true, false, 0, 0,
        )];
        let dir_counts = crate::arena::precompute_dir_counts(&nodes);
        let snapshot = FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(crate::arena::NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        };

        // 1. Verify TableProviderWrapper for_selected_rows and for_all_rows
        let provider = crate::gui::explorer::TableProviderWrapper::new(
            &snapshot,
            crate::time_utils::TimeFormat::default(),
        );
        let mut state = egui_table_kit::state::TableState::new("test_table", 0);
        state.selected_rows.insert(0);

        let mut row_names = Vec::new();
        provider.for_selected_rows(&state, &mut |row| {
            if let Some(cell) = row.cell(0) {
                row_names.push(cell.0.to_string());
            }
            Ok(())
        })?;
        assert_eq!(row_names, vec!["C:\\TestFolder"]);

        let mut all_row_names = Vec::new();
        provider.for_all_rows(&mut |row| {
            if let Some(cell) = row.cell(0) {
                all_row_names.push(cell.0.to_string());
            }
            Ok(())
        })?;
        assert_eq!(all_row_names, vec!["C:\\TestFolder"]);

        // 2. Verify row_matches
        let mut filter = egui_table_kit::filter::Filter::default();
        filter.search.set_text("Folder");
        filter.search.open();
        assert!(provider.row_matches(&state, 0, &[(0, filter.clone())], None));

        // Searching for the UNC prefix should not match if it's stripped
        let mut filter_unc = egui_table_kit::filter::Filter::default();
        filter_unc.search.set_text(r"\\?\");
        filter_unc.search.open();
        assert!(!provider.row_matches(&state, 0, &[(0, filter_unc)], None));

        Ok(())
    }

    #[test]
    fn test_packaged_licenses_blob_loads() -> Result<(), crate::EdirstatError> {
        // Guards the assets/ relocation into this crate: include_packed! paths
        // resolve against CARGO_MANIFEST_DIR, so the crate only builds and the
        // About-modal blob only loads when assets/licenses ships inside
        // edirstat-gui (required for crates.io packaging).
        #[cfg(target_os = "linux")]
        let bytes = include_packed::include_packed!("assets/licenses/linux.md");
        #[cfg(target_os = "windows")]
        let bytes = include_packed::include_packed!("assets/licenses/windows.md");
        #[cfg(target_os = "macos")]
        let bytes = include_packed::include_packed!("assets/licenses/macos.md");
        #[cfg(target_family = "wasm")]
        let bytes = include_packed::include_packed!("assets/licenses/web.md");
        #[cfg(not(any(
            target_os = "linux",
            target_os = "windows",
            target_os = "macos",
            target_family = "wasm"
        )))]
        let bytes = include_packed::include_packed!("assets/licenses/linux.md");

        assert_ne!(bytes, Vec::<u8>::new());
        let text = String::from_utf8(bytes).map_err(std::io::Error::other)?;
        assert!(
            text.contains("MIT"),
            "license bundle should list the MIT license"
        );
        Ok(())
    }

    #[test]
    #[cfg(not(target_family = "wasm"))]
    fn test_execute_deletion_handles_broken_symlinks_and_dir_symlinks()
    -> Result<(), crate::EdirstatError> {
        let temp_dir = std::env::current_dir()?
            .join("target")
            .join("test_gui_deletion_symlinks");
        let _ = std::fs::remove_dir_all(&temp_dir);
        std::fs::create_dir_all(&temp_dir)?;

        let target_dir = temp_dir.join("real_dir");
        std::fs::create_dir_all(&target_dir)?;
        let keep_file = target_dir.join("keep.txt");
        std::fs::write(&keep_file, b"do not delete")?;

        let regular_file = temp_dir.join("regular.txt");
        std::fs::write(&regular_file, b"delete me")?;

        #[cfg(unix)]
        let (broken_symlink, dir_symlink) = {
            let broken = temp_dir.join("broken_link.txt");
            std::os::unix::fs::symlink(temp_dir.join("nonexistent_target.txt"), &broken)?;
            let dir_link = temp_dir.join("dir_link");
            std::os::unix::fs::symlink(&target_dir, &dir_link)?;
            (broken, dir_link)
        };

        let mut pool = StringPool::new();
        let root_id = pool.get_or_insert(temp_dir.to_string_lossy().as_bytes());
        let reg_id = pool.get_or_insert(b"regular.txt");

        #[cfg(unix)]
        let (broken_id, dir_sym_id) = (
            pool.get_or_insert(b"broken_link.txt"),
            pool.get_or_insert(b"dir_link"),
        );

        // Only Unix appends the symlink nodes below.
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut nodes = vec![
            FileNode::new(root_id, None, true, false, 0, 0),
            FileNode::new(reg_id, Some(0), false, false, 0, 0),
        ];

        #[cfg(unix)]
        {
            nodes.push(FileNode::new(broken_id, Some(0), false, true, 0, 0));
            nodes.push(FileNode::new(dir_sym_id, Some(0), false, true, 0, 0));
        }

        let dir_counts = crate::arena::precompute_dir_counts(&nodes);
        let shared_state = Arc::new(SharedState::new());
        shared_state.store_snapshot(FileArenaSnapshot {
            extensions: crate::extensions::ExtensionStore::default(),
            nodes: Arc::new(crate::arena::NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            dir_counts: Arc::new(dir_counts),
        });

        let mut app = GuiApp::new(shared_state, None, None, false);

        #[cfg(not(unix))]
        let delete_indices = vec![1];
        #[cfg(unix)]
        let delete_indices = vec![1, 2, 3];

        app.execute_deletion(&delete_indices, false, &egui::Context::default());

        let command = app.command_rx.recv().map_err(|_e| {
            crate::EdirstatError::OutOfRange("Failed to receive completed command")
        })?;

        match command {
            crate::gui::operations::AppCommand::BackgroundOpCompleted(
                crate::gui::operations::BackgroundOpResult::Deletion {
                    successfully_deleted,
                    failures,
                    ..
                },
            ) => {
                assert!(failures.is_empty(), "Deletion failures: {failures:?}");
                assert_eq!(successfully_deleted.len(), delete_indices.len());
            }
            other => panic!("Unexpected command: {other:?}"),
        }

        // Verify regular file is deleted
        assert!(!regular_file.exists());

        #[cfg(unix)]
        {
            // Verify broken symlink entry was deleted from disk
            assert!(broken_symlink.symlink_metadata().is_err());

            // Verify dir symlink was unlinked from disk
            assert!(dir_symlink.symlink_metadata().is_err());

            // CRITICAL: verify the target directory and its contents were NOT deleted!
            assert!(target_dir.exists());
            assert!(keep_file.exists());
        }

        let _ = std::fs::remove_dir_all(&temp_dir);
        Ok(())
    }

    #[test]
    fn edirstat_license_is_embedded_and_matches_root() {
        assert_ne!(EDIRSTAT_LICENSE, "");
        assert!(EDIRSTAT_LICENSE.contains("MIT License"));
        assert!(EDIRSTAT_LICENSE.contains("Cody Neiman"));

        let root_license = include_str!("../../../../LICENSE");
        assert_eq!(EDIRSTAT_LICENSE, root_license);
    }
}
