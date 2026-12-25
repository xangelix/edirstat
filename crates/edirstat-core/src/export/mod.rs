//! A finished scan as a list of files and folders, for other programs.

use std::io;

use crate::arena::{FileArenaSnapshot, FileNode, SizeMetric, clean_unc_path, size_metric};

pub mod csv;
#[cfg(feature = "export-parquet")]
pub mod parquet;

/// A file's sizes, or a folder's with everything in it.
#[derive(Clone, Copy)]
struct Sizes {
    logical: u64,
    on_disk: u64,
}

/// Every node's size as the metric counts it that `nodes` don't: folders have only one, so this
/// one is added up here.
fn other_sizes(nodes: &[FileNode], metric: SizeMetric) -> Vec<u64> {
    let other = match metric {
        SizeMetric::Logical => SizeMetric::OnDisk,
        SizeMetric::OnDisk => SizeMetric::Logical,
    };
    if nodes.iter().all(|node| node.other_size().is_none()) {
        return Vec::new(); // the same
    }
    let mut sizes = vec![0u64; nodes.len()];
    for (idx, node) in nodes.iter().enumerate().rev() {
        if !node.is_directory() {
            sizes[idx] = node.size_by(other);
        }
        if let Some(parent) = node.parent_opt().filter(|&parent| (parent as usize) < idx) {
            sizes[parent as usize] = sizes[parent as usize].saturating_add(sizes[idx]);
        }
    }
    sizes
}

/// Calls `visit` with every file and folder and its full path, a folder before what is in it,
/// and returns how many there were. `push` appends a name to a path, escaped as the format needs.
///
/// Only the path at hand is kept in memory, and one size for each node. Nodes that have left the tree are not visited.
fn walk(
    snapshot: &FileArenaSnapshot,
    push: impl Fn(&mut String, &str),
    mut visit: impl FnMut(&FileNode, &str, Sizes) -> io::Result<()>,
) -> io::Result<u64> {
    let nodes: &[FileNode] = &snapshot.nodes;
    let metric = size_metric(nodes);
    let others = other_sizes(nodes, metric);
    let mut path = String::new();
    // How long the path was before the name of each folder on the way down
    let mut lengths: Vec<usize> = Vec::new();
    let mut separator = '/';
    let mut count = 0;
    let mut next = (!nodes.is_empty()).then_some(0);
    while let Some((idx, node)) = next.and_then(|idx: u32| Some((idx, nodes.get(idx as usize)?))) {
        let name = snapshot.string_pool.get(node.name_id).unwrap_or_default();
        let parent_len = path.len();
        if lengths.is_empty() {
            let root = clean_unc_path(name);
            if root.contains('\\') && !root.starts_with('/') {
                separator = '\\';
            }
            push(&mut path, &root);
        } else {
            if !path.ends_with(separator) {
                path.push(separator);
            }
            push(&mut path, name);
        }
        let other = others.get(idx as usize).copied().unwrap_or(node.size);
        let (logical, on_disk) = match metric {
            SizeMetric::Logical => (node.size, other),
            SizeMetric::OnDisk => (other, node.size),
        };
        visit(node, &path, Sizes { logical, on_disk })?;
        count += 1;

        // Into the folder, or on to what comes after it: beside it, or beside a folder above
        lengths.push(parent_len);
        next = node.first_child_opt();
        let mut at = node;
        while next.is_none()
            && let Some(len) = lengths.pop()
            && !lengths.is_empty()
        {
            path.truncate(len);
            next = at.next_sibling_opt();
            if next.is_none() {
                let Some(parent) = at.parent_opt().and_then(|idx| nodes.get(idx as usize)) else {
                    break;
                };
                at = parent;
            }
        }
    }
    Ok(count)
}

/// What the lists call a node.
const fn kind(node: &FileNode) -> &'static str {
    if node.is_symlink() {
        "link"
    } else if node.is_directory() {
        "directory"
    } else if node.is_special() {
        "special"
    } else {
        "file"
    }
}
