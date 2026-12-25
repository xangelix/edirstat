//! A scan as Parquet, for databases and data tools (`export-parquet` feature).
//!
//! The rows and columns are those of [`super::csv`], with types of their own: the sizes and
//! `files` are 64-bit integers, `modified` and `created` timestamps in UTC. What is empty there is null.
//!
//! Rows are gathered in groups of [`GROUP_ROWS`], which is all that is kept in memory.

use std::{
    io::{self, Write},
    sync::Arc,
};

use bytes::Bytes;
use parquet::{
    basic::{Compression, Encoding, ZstdLevel},
    data_type::{ByteArray, ByteArrayType, DataType, Int64Type},
    errors::ParquetError,
    file::{
        properties::WriterProperties,
        writer::{SerializedFileWriter, SerializedRowGroupWriter},
    },
    schema::{parser::parse_message_type, types::ColumnPath},
};

use super::{Sizes, kind, walk};
use crate::arena::{FileArenaSnapshot, FileNode};

/// How many rows are written at a time.
pub const GROUP_ROWS: usize = 128 * 1024;

const SCHEMA: &str = "
message scan {
    required binary type (STRING);
    required binary path (STRING);
    required int64 size;
    required int64 size_on_disk;
    optional int64 files;
    optional int64 modified (TIMESTAMP(MILLIS, true));
    optional int64 created (TIMESTAMP(MILLIS, true));
}";

/// Writes every file and folder of `snapshot` to `out`, and returns how many there were.
///
/// # Errors
/// If writing fails.
pub fn write_parquet(snapshot: &FileArenaSnapshot, out: impl Write + Send) -> io::Result<u64> {
    let schema = Arc::new(parse_message_type(SCHEMA).map_err(to_io)?);
    let path = ColumnPath::from("path");
    let properties = WriterProperties::builder()
        .set_compression(Compression::ZSTD(ZstdLevel::default()))
        // Paths begin like the one before
        .set_column_dictionary_enabled(path.clone(), false)
        .set_column_encoding(path, Encoding::DELTA_BYTE_ARRAY)
        .build();
    let mut file = SerializedFileWriter::new(out, schema, Arc::new(properties)).map_err(to_io)?;

    let mut rows = Rows::default();
    let count = walk(snapshot, String::push_str, |node, path, sizes| {
        rows.push(node, path, sizes);
        if rows.kinds.len() == GROUP_ROWS {
            rows.write(&mut file)?;
        }
        Ok(())
    })?;
    if !rows.kinds.is_empty() {
        rows.write(&mut file)?;
    }
    file.close().map_err(to_io)?;
    Ok(count)
}

/// A column that can be empty: its values, and for each row, whether it has one.
#[derive(Default)]
struct Optional {
    values: Vec<i64>,
    present: Vec<i16>,
}

impl Optional {
    fn push(&mut self, value: Option<i64>) {
        self.present.push(i16::from(value.is_some()));
        self.values.extend(value);
    }
}

/// The rows of a group, by column.
#[derive(Default)]
struct Rows {
    kinds: Vec<ByteArray>,
    /// The paths, one after another, and where each ends.
    paths: Vec<u8>,
    path_ends: Vec<usize>,
    sizes: Vec<i64>,
    sizes_on_disk: Vec<i64>,
    files: Optional,
    modified: Optional,
    created: Optional,
}

impl Rows {
    fn push(&mut self, node: &FileNode, path: &str, sizes: Sizes) {
        let time = |seconds: u32| (seconds != 0).then(|| i64::from(seconds) * 1000);
        self.kinds
            .push(Bytes::from_static(kind(node).as_bytes()).into());
        self.paths.extend_from_slice(path.as_bytes());
        self.path_ends.push(self.paths.len());
        let size = |size: u64| i64::try_from(size).unwrap_or(i64::MAX);
        self.sizes.push(size(sizes.logical));
        self.sizes_on_disk.push(size(sizes.on_disk));
        self.files
            .push(node.is_directory().then(|| i64::from(node.file_count())));
        self.modified.push(time(node.modified_timestamp));
        self.created.push(time(node.created_timestamp));
    }

    /// Writes these rows as a group, and starts anew.
    fn write<W: Write + Send>(&mut self, file: &mut SerializedFileWriter<W>) -> io::Result<()> {
        let rows = std::mem::take(self);
        let all = Bytes::from(rows.paths);
        let mut start = 0;
        let paths: Vec<ByteArray> = rows
            .path_ends
            .iter()
            .map(|&end| all.slice(std::mem::replace(&mut start, end)..end).into())
            .collect();

        let mut group = file.next_row_group().map_err(to_io)?;
        column::<ByteArrayType, _>(&mut group, &rows.kinds, None)?;
        column::<ByteArrayType, _>(&mut group, &paths, None)?;
        column::<Int64Type, _>(&mut group, &rows.sizes, None)?;
        column::<Int64Type, _>(&mut group, &rows.sizes_on_disk, None)?;
        for column_of in [&rows.files, &rows.modified, &rows.created] {
            column::<Int64Type, _>(&mut group, &column_of.values, Some(&column_of.present))?;
        }
        group.close().map_err(to_io)?;
        Ok(())
    }
}

/// Writes the group's next column.
fn column<T: DataType, W: Write + Send>(
    group: &mut SerializedRowGroupWriter<'_, W>,
    values: &[T::T],
    present: Option<&[i16]>,
) -> io::Result<()> {
    let mut column = group
        .next_column()
        .map_err(to_io)?
        .ok_or_else(|| io::Error::other("more columns than the schema has"))?;
    column
        .typed::<T>()
        .write_batch(values, present, None)
        .map_err(to_io)?;
    column.close().map_err(to_io)
}

fn to_io(error: ParquetError) -> io::Error {
    match error {
        ParquetError::External(inner) => match inner.downcast::<io::Error>() {
            Ok(error) => *error,
            Err(inner) => io::Error::other(inner),
        },
        error => io::Error::other(error),
    }
}

#[cfg(test)]
mod tests {
    use parquet::{
        file::reader::{FileReader as _, SerializedFileReader},
        record::Field,
    };

    use super::*;
    use crate::arena::{NodeStorage, StringPool};

    #[test]
    fn every_row_can_be_read_again() -> Result<(), Box<dyn std::error::Error>> {
        // A folder with enough files for a second group of rows
        let count = GROUP_ROWS as u32 + 10;
        let mut pool = StringPool::new();
        let root = pool.get_or_insert(b"/data");
        let mut nodes = vec![FileNode::new(root, None, true, false, 0, 7)];
        nodes[0].first_child = 1;
        nodes[0].set_file_count(count);
        nodes[0].size = u64::MAX;
        for i in 1..=count {
            let name = pool.get_or_insert(format!("a \"{i}\"\n").as_bytes());
            let mut node = FileNode::new(name, Some(0), false, i % 2 == 0, i, 0);
            node.size = u64::from(i) * 10;
            node.next_sibling = if i < count {
                i + 1
            } else {
                crate::arena::NO_INDEX
            };
            nodes.push(node);
        }
        let snapshot = FileArenaSnapshot {
            dir_counts: Arc::default(),
            nodes: Arc::new(NodeStorage::Owned(nodes)),
            string_pool: Arc::new(pool),
            extensions: crate::extensions::ExtensionStore::default(),
        };
        let mut out = Vec::new();
        assert_eq!(write_parquet(&snapshot, &mut out)?, u64::from(count) + 1);

        let reader = SerializedFileReader::new(Bytes::from(out))?;
        assert_eq!(reader.metadata().num_row_groups(), 2);
        let mut read = 0;
        for (i, row) in (0i64..).zip(reader.get_row_iter(None)?) {
            let row = row?;
            let fields: Vec<&Field> = row.get_column_iter().map(|(_, field)| field).collect();
            let text = |text: &str| Field::Str(text.to_owned());
            let expected = if i == 0 {
                [
                    text("directory"),
                    text("/data"),
                    Field::Long(i64::MAX),
                    Field::Long(i64::MAX),
                    Field::Long(i64::from(count)),
                    Field::Null,
                    Field::TimestampMillis(7000),
                ]
            } else {
                [
                    text(if i % 2 == 0 { "link" } else { "file" }),
                    text(&format!("/data/a \"{i}\"\n")),
                    Field::Long(i * 10),
                    Field::Long(i * 10),
                    Field::Null,
                    Field::TimestampMillis(i * 1000),
                    Field::Null,
                ]
            };
            assert_eq!(fields, expected.iter().collect::<Vec<_>>());
            read += 1;
        }
        assert_eq!(read, i64::from(count) + 1);
        Ok(())
    }
}
