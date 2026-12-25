//! A scan as CSV, for scripts, spreadsheets and databases.
//!
//! One row per file and folder, a folder before what is in it:
//!
//! | Column | |
//! |---|---|
//! | `type` | `file`, `directory`, `link` or `special` (pipes, sockets, devices) |
//! | `path` | the full path, always quoted |
//! | `size` | the length in bytes, a folder's with everything in it |
//! | `size_on_disk` | the space it takes on disk, likewise |
//! | `files` | how many files a folder has in it, at any depth; empty for anything else |
//! | `modified`, `created` | `YYYY-MM-DD HH:MM:SS` in UTC, a folder's the newest of anything in it; empty when unknown |
//!
//! The rows are written as the tree is walked: beside the write buffer, only the current path
//! and one size for each row are kept in memory.

use std::io::{self, Write};

use chrono::{DateTime, Datelike as _, Timelike as _};

use super::{Sizes, kind, walk};
use crate::arena::{FileArenaSnapshot, FileNode};

/// The first line.
pub const HEADER: &str = "type,path,size,size_on_disk,files,modified,created";

/// Writes every file and folder of `snapshot` to `out`, which needs no buffer of its own, and
/// returns how many there were.
///
/// # Errors
/// If writing fails.
pub fn write_csv(snapshot: &FileArenaSnapshot, mut out: impl Write) -> io::Result<u64> {
    const FULL: usize = 256 * 1024;
    let mut rows = Vec::with_capacity(FULL + 4096);
    rows.extend_from_slice(HEADER.as_bytes());
    rows.push(b'\n');

    let count = walk(snapshot, push_quoted, |node, path, sizes| {
        write_row(&mut rows, node, path, sizes)?;
        if rows.len() >= FULL {
            out.write_all(&rows)?;
            rows.clear();
        }
        Ok(())
    })?;
    out.write_all(&rows)?;
    out.flush()?;
    Ok(count)
}

fn write_row(rows: &mut Vec<u8>, node: &FileNode, path: &str, sizes: Sizes) -> io::Result<()> {
    let kind = kind(node);
    write!(rows, "{kind},\"")?;
    rows.extend_from_slice(path.as_bytes());
    write!(rows, "\",{},{},", sizes.logical, sizes.on_disk)?;
    if node.is_directory() {
        write!(rows, "{}", node.file_count())?;
    }
    rows.push(b',');
    push_time(rows, node.modified_timestamp);
    rows.push(b',');
    push_time(rows, node.created_timestamp);
    rows.push(b'\n');
    Ok(())
}

/// Appends `text` with every quote doubled, as CSV has them.
fn push_quoted(path: &mut String, text: &str) {
    for (i, part) in text.split('"').enumerate() {
        if i > 0 {
            path.push_str("\"\"");
        }
        path.push_str(part);
    }
}

/// Appends a time, or nothing for an unknown one. (Much faster than chrono's `format`.)
fn push_time(rows: &mut Vec<u8>, timestamp: u32) {
    let digits = |value: u32| [b'0' + (value / 10 % 10) as u8, b'0' + (value % 10) as u8];
    if timestamp == 0 {
        return;
    }
    if let Some(time) = DateTime::from_timestamp(i64::from(timestamp), 0) {
        let year = time.year().unsigned_abs();
        rows.extend(digits(year / 100));
        rows.extend(digits(year));
        for (before, value) in [
            (b'-', time.month()),
            (b'-', time.day()),
            (b' ', time.hour()),
            (b':', time.minute()),
            (b':', time.second()),
        ] {
            rows.push(before);
            rows.extend(digits(value));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::arena::{NodeStorage, StringPool, precompute_dir_counts};

    /// `(name, parent, is a folder)`, children in the order given.
    fn snapshot(entries: &[(&str, Option<u32>, bool)]) -> FileArenaSnapshot {
        let mut pool = StringPool::new();
        let mut nodes: Vec<FileNode> = Vec::new();
        for (i, &(name, parent, is_dir)) in entries.iter().enumerate() {
            let name = pool.get_or_insert(name.as_bytes());
            let mut node = FileNode::new(name, parent, is_dir, false, 0, 0);
            node.size = i as u64;
            nodes.push(node);
            let Some(parent) = parent else { continue };
            let mut last = nodes[parent as usize].first_child_opt();
            while let Some(next) = last.and_then(|idx| nodes[idx as usize].next_sibling_opt()) {
                last = Some(next);
            }
            match last {
                Some(last) => nodes[last as usize].next_sibling = i as u32,
                None => nodes[parent as usize].first_child = i as u32,
            }
        }
        FileArenaSnapshot {
            dir_counts: Arc::new(precompute_dir_counts(&nodes)),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            extensions: crate::extensions::ExtensionStore::default(),
        }
    }

    fn csv(snapshot: &FileArenaSnapshot) -> io::Result<String> {
        let mut out = Vec::new();
        let rows = write_csv(snapshot, &mut out)?;
        let text = String::from_utf8_lossy(&out).into_owned();
        assert_eq!(text.matches('\n').count() as u64, rows + 1);
        Ok(text)
    }

    #[test]
    fn a_row_for_everything_folders_first() -> io::Result<()> {
        let mut snapshot = snapshot(&[
            ("/data", None, true),
            ("a", Some(0), true),
            ("z.txt", Some(0), false),
            ("b", Some(1), true),
            ("x, \"y\".rs", Some(3), false),
            ("pipe", Some(3), false),
            ("empty", Some(1), true),
            ("link", Some(6), false),
            ("gone", None, true), // left the tree, as after a delete
        ]);
        let mut nodes = snapshot.nodes.to_vec();
        nodes[0].set_file_count(4);
        nodes[2].modified_timestamp = 951_868_799; // the last second of a leap day
        nodes[2].created_timestamp = u32::MAX;
        nodes[5].flags |= FileNode::FLAG_SPECIAL;
        nodes[7].flags |= FileNode::FLAG_SYMLINK;
        snapshot.nodes = Arc::new(NodeStorage::Owned(nodes));
        assert_eq!(
            csv(&snapshot)?,
            r#"type,path,size,size_on_disk,files,modified,created
directory,"/data",0,0,4,,
directory,"/data/a",1,1,0,,
directory,"/data/a/b",3,3,0,,
file,"/data/a/b/x, ""y"".rs",4,4,,,
special,"/data/a/b/pipe",5,5,,,
directory,"/data/a/empty",6,6,0,,
link,"/data/a/empty/link",7,7,,,
file,"/data/z.txt",2,2,,2000-02-29 23:59:59,2106-02-07 06:28:15
"#
        );
        Ok(())
    }

    #[test]
    fn both_sizes_whichever_one_the_scan_counts() -> io::Result<()> {
        let mut snapshot = snapshot(&[
            ("/data", None, true),
            ("a", Some(0), true),
            ("disk.img", Some(1), false),
            ("b", Some(0), false),
        ]);
        let mut nodes = snapshot.nodes.to_vec();
        nodes[2].set_sizes(1000, 40, crate::arena::SizeMetric::Logical);
        nodes[3].set_sizes(5, 10, crate::arena::SizeMetric::Logical);
        (nodes[0].size, nodes[1].size) = (1005, 1000);
        for metric in [
            crate::arena::SizeMetric::Logical,
            crate::arena::SizeMetric::OnDisk,
        ] {
            crate::arena::set_size_metric(&mut nodes, metric);
            snapshot.nodes = Arc::new(NodeStorage::Owned(nodes.clone()));
            let rows = [
                "directory,\"/data\",1005,50,0,,",
                "directory,\"/data/a\",1000,40,0,,",
                "file,\"/data/a/disk.img\",1000,40,,,",
                "file,\"/data/b\",5,10,,,",
            ];
            assert_eq!(csv(&snapshot)?.lines().skip(1).collect::<Vec<_>>(), rows);
        }
        Ok(())
    }

    #[test]
    fn paths_are_those_of_their_platform() -> io::Result<()> {
        for (root, file) in [
            ("/", "/a/b"),
            ("/odd\\name", "/odd\\name/a/b"),
            (r"C:\", r"C:\a\b"),
            (r"\\?\C:\data", r"C:\data\a\b"),
            (r"\\?\UNC\server\share", r"\\server\share\a\b"),
        ] {
            let snapshot = snapshot(&[
                (root, None, true),
                ("a", Some(0), true),
                ("b", Some(1), false),
            ]);
            let text = csv(&snapshot)?;
            assert!(text.contains(&format!("file,\"{file}\",2,2,")), "{text}");
        }
        Ok(())
    }

    #[test]
    fn an_empty_scan_is_only_a_header() -> io::Result<()> {
        assert_eq!(csv(&snapshot(&[]))?, format!("{HEADER}\n"));
        assert_eq!(csv(&snapshot(&[("/", None, true)]))?.lines().count(), 2);
        Ok(())
    }
}
