//! The ZIP archive that a project is, with every check of its structure. What `rawzip` checks is not enough for a
//! file that anyone may have made: it leaves to its caller the names, order, sizes and places of the entries.

use std::io::{ErrorKind as IoErrorKind, Read, Write};

use rawzip::{
    CompressionMethod, ErrorKind, RECOMMENDED_BUFFER_SIZE, ReaderAt, ZipArchive, ZipArchiveWriter,
    ZipEntry, ZipLocator,
};

use crate::error::ProjectError;
use crate::table::quote;

/// The largest project, to keep memory use bounded. One from an X-E3 photo has about 50 MB.
pub const MAX_FILE_BYTES: u64 = 1 << 30;

/// What the error says for a larger one.
pub const TOO_LARGE: &str = "it is larger than 1 GiB, the most a project may be";

/// The highest number of a snapshot.
const LAST_SNAPSHOT: u16 = 9999;

/// How much of an entry is read at once.
const CHUNK_BYTES: usize = 1 << 16;

/// An entry of a project. Their order here is their order in the file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum EntryName {
    /// The format version, and what is needed to use the sensor values.
    Description,
    /// The sensor values.
    SensorValues,
    /// The metadata.
    Metadata,
    /// The snapshot with this number, from 1.
    Snapshot(u16),
    /// The current state.
    State,
}

impl EntryName {
    /// The entries that every project has.
    const REQUIRED: [Self; 4] = [
        Self::Description,
        Self::SensorValues,
        Self::Metadata,
        Self::State,
    ];

    /// The name in the archive.
    pub fn path(self) -> String {
        match self {
            Self::Description => "project.toml".to_owned(),
            Self::SensorValues => "sensor_values".to_owned(),
            Self::Metadata => "metadata.toml".to_owned(),
            Self::Snapshot(number) => format!("snapshots/{number:04}.toml"),
            Self::State => "edits.toml".to_owned(),
        }
    }

    /// The entry with this name in the archive, if a project can have it.
    fn from_path(path: &[u8]) -> Option<Self> {
        let path = std::str::from_utf8(path).ok()?;
        let required = Self::REQUIRED.into_iter().find(|name| name.path() == path);
        required.or_else(|| {
            let number = path.strip_prefix("snapshots/")?.strip_suffix(".toml")?;
            let name = Self::Snapshot(number.parse().ok()?);
            // So that there is only one way to write each number.
            let allowed = Self::Snapshot(1)..=Self::Snapshot(LAST_SNAPSHOT);
            (allowed.contains(&name) && name.path() == path).then_some(name)
        })
    }
}

/// The error for a file with this problem.
fn damaged(problem: impl Into<String>) -> ProjectError {
    ProjectError::Damaged(problem.into())
}

/// The error for an entry with this problem.
fn damaged_entry(name: EntryName, problem: &str) -> ProjectError {
    damaged(format!("its entry {:?} {problem}", name.path()))
}

/// What went wrong when reading: the system's error, or else `problem`.
fn to_error(error: rawzip::Error, problem: ProjectError) -> ProjectError {
    match error.into_kind() {
        ErrorKind::IO(error) => from_io(error, problem),
        _ => problem,
    }
}

/// The same for an error that the standard library's types carry.
fn from_io(error: std::io::Error, problem: ProjectError) -> ProjectError {
    match error.kind() {
        // The file ends too early, or a checksum or size is wrong.
        IoErrorKind::UnexpectedEof | IoErrorKind::InvalidData => problem,
        _ => ProjectError::Read(error),
    }
}

/// One entry, whose structure was checked. Its content was not.
struct Entry<'a, R> {
    name: EntryName,
    size: u64,
    content: ZipEntry<'a, R>,
}

/// A ZIP archive that may be a project.
pub struct Archive<R> {
    zip: ZipArchive<R>,
}

/// The entries of a project, whose structure was checked.
pub struct Entries<'a, R>(Vec<Entry<'a, R>>);

impl<R: ReaderAt> Archive<R> {
    /// The archive in this file of `length` bytes.
    pub fn open(file: R, length: u64) -> Result<Self, ProjectError> {
        if length > MAX_FILE_BYTES {
            return Err(ProjectError::TooMuch(TOO_LARGE));
        }
        let mut buffer = vec![0; RECOMMENDED_BUFFER_SIZE];
        let zip = ZipLocator::new()
            .locate_in_reader(file, &mut buffer, length)
            .map_err(|(_, error)| to_error(error, ProjectError::NotAProject))?;
        if zip.end_offset() != length {
            return Err(damaged("something follows its end"));
        }
        Ok(Self { zip })
    }

    /// The entry that says the version of the format, which is the first one. It is read on its own, since a
    /// newer version may have other entries.
    pub fn description(&self, limit: u64) -> Result<String, ProjectError> {
        let first = self.checked(1)?;
        first.text(EntryName::Description, limit)
    }

    /// All the entries, which must be those of a project.
    pub fn entries(&self) -> Result<Entries<'_, R>, ProjectError> {
        // One more than there can be is enough to find a mistake.
        let all = self.checked(EntryName::REQUIRED.len() + usize::from(LAST_SNAPSHOT) + 1)?;
        for name in EntryName::REQUIRED {
            all.find(name)?;
        }
        Ok(all)
    }

    /// Up to the first `most` entries, each of which was checked by itself and against those before it.
    fn checked(&self, most: usize) -> Result<Entries<'_, R>, ProjectError> {
        let broken = || damaged("its list of entries is broken");
        let mut buffer = vec![0; RECOMMENDED_BUFFER_SIZE];
        let mut listed = self.zip.entries(&mut buffer);
        let mut entries: Vec<Entry<'_, R>> = Vec::new();
        // Where the entry before ends.
        let mut end = 0;
        while entries.len() < most {
            let header = listed
                .next_entry()
                .map_err(|error| to_error(error, broken()))?;
            let Some(header) = header else { break };
            let path = header.file_path();
            let path: &[u8] = path.as_ref();
            let Some(name) = EntryName::from_path(path) else {
                let path = quote(&String::from_utf8_lossy(path));
                return Err(damaged(format!("it has an unexpected entry, {path}")));
            };
            if entries.iter().any(|entry| entry.name == name) {
                return Err(damaged_entry(name, "is repeated"));
            }
            if entries.last().is_some_and(|last| last.name > name) {
                return Err(damaged_entry(name, "is not in its place"));
            }
            if header.compression_method() != CompressionMethod::STORE {
                return Err(damaged_entry(name, "is compressed"));
            }
            if header.flags().is_encrypted() {
                return Err(damaged_entry(name, "is encrypted"));
            }
            let size = header.uncompressed_size_hint();
            if header.compressed_size_hint() != size {
                return Err(damaged_entry(name, "has two different sizes"));
            }
            let start = header.local_header_offset();
            let misplaced = || damaged_entry(name, "is not where the list of entries says");
            let content = self
                .zip
                .get_entry(header.wayfinder())
                .map_err(|error| to_error(error, misplaced()))?;
            let mut local = [0; 1024];
            let local = content
                .local_header(&mut local)
                .map_err(|error| to_error(error, misplaced()))?;
            if local.file_path().as_ref() != path
                || local.compression_method() != CompressionMethod::STORE
            {
                return Err(misplaced());
            }
            let (_, content_end) = content.compressed_data_range();
            if start < end || content_end > self.zip.directory_offset() {
                return Err(damaged_entry(name, "overlaps something else"));
            }
            end = content_end;
            entries.push(Entry {
                name,
                size,
                content,
            });
        }
        Ok(Entries(entries))
    }
}

impl<R: ReaderAt> Entries<'_, R> {
    /// The entry with this name.
    fn find(&self, name: EntryName) -> Result<&Entry<'_, R>, ProjectError> {
        let found = self.0.iter().find(|entry| entry.name == name);
        found.ok_or_else(|| damaged_entry(name, "is missing"))
    }

    /// The numbers of the snapshots, in their order.
    pub fn snapshots(&self) -> Vec<u16> {
        let numbers = self.0.iter().filter_map(|entry| match entry.name {
            EntryName::Snapshot(number) => Some(number),
            _ => None,
        });
        numbers.collect()
    }

    /// The text in this entry, which may have `limit` bytes.
    pub fn text(&self, name: EntryName, limit: u64) -> Result<String, ProjectError> {
        let entry = self.find(name)?;
        if entry.size > limit {
            return Err(damaged_entry(name, "is too large"));
        }
        // The entry was found to lie inside the file, so the file is at least as large.
        let mut bytes = Vec::with_capacity(usize::try_from(entry.size).unwrap_or_default());
        entry.read(|chunk| bytes.extend_from_slice(chunk))?;
        String::from_utf8(bytes).map_err(|_| damaged_entry(name, "is not text in UTF-8"))
    }

    /// The numbers in the entry with the sensor values, of which there must be `count`.
    pub fn sensor_values(&self, count: usize) -> Result<Vec<u16>, ProjectError> {
        let name = EntryName::SensorValues;
        let entry = self.find(name)?;
        if (count as u64).checked_mul(2) != Some(entry.size) {
            return Err(damaged_entry(name, "has the wrong size for its sensor"));
        }
        // As in `text`, the file is at least as large.
        let mut values = Vec::with_capacity(count);
        // Every chunk but the last is full, and so has an even number of bytes.
        entry.read(|chunk| {
            let pairs = chunk.as_chunks::<2>().0.iter();
            values.extend(pairs.map(|pair| u16::from_le_bytes(*pair)));
        })?;
        Ok(values)
    }
}

impl<R: ReaderAt> Entry<'_, R> {
    /// Gives the content to `take`, in chunks that are full except for the last, and checks it against the
    /// checksum.
    fn read(&self, mut take: impl FnMut(&[u8])) -> Result<(), ProjectError> {
        let mut reader = self.content.verifying_reader(self.content.reader());
        let mut chunk = [0; CHUNK_BYTES];
        let mut left = self.size;
        loop {
            let length = left.min(CHUNK_BYTES as u64) as usize;
            reader
                .read_exact(&mut chunk[..length])
                .map_err(|error| from_io(error, self.wrong_checksum()))?;
            take(&chunk[..length]);
            left -= length as u64;
            if left == 0 {
                break;
            }
        }
        // Without any content nothing was read yet, and so nothing was checked.
        let more = reader
            .read(&mut chunk[..1])
            .map_err(|error| from_io(error, self.wrong_checksum()))?;
        if more == 0 {
            Ok(())
        } else {
            Err(self.wrong_checksum())
        }
    }

    fn wrong_checksum(&self) -> ProjectError {
        damaged_entry(self.name, "is not as it was saved: its checksum is wrong")
    }
}

/// Writes the archive of a project, entry by entry. Everything in it follows from the entries, so the same ones
/// always give the same file.
pub struct ArchiveWriter<W>(ZipArchiveWriter<W>);

impl<W: Write> ArchiveWriter<W> {
    /// An archive that is written to `out`.
    pub fn new(out: W) -> Self {
        Self(ZipArchiveWriter::new(out))
    }

    /// Adds an entry, with the content that these chunks give.
    pub fn add(
        &mut self,
        name: EntryName,
        chunks: impl IntoIterator<Item = impl AsRef<[u8]>>,
    ) -> Result<(), ProjectError> {
        let path = name.path();
        let file = self.0.new_file(path.as_str());
        let file = file.compression_method(CompressionMethod::STORE);
        let (mut entry, config) = file.start().map_err(to_write_error)?;
        let mut content = config.wrap(&mut entry);
        for chunk in chunks {
            content
                .write_all(chunk.as_ref())
                .map_err(ProjectError::Write)?;
        }
        let (_, descriptor) = content.finish().map_err(to_write_error)?;
        entry.finish(descriptor).map_err(to_write_error)?;
        Ok(())
    }

    /// Completes the archive.
    pub fn finish(self) -> Result<(), ProjectError> {
        self.0.finish().map(|_| ()).map_err(to_write_error)
    }
}

fn to_write_error(error: rawzip::Error) -> ProjectError {
    ProjectError::Write(match error.into_kind() {
        ErrorKind::IO(error) => error,
        other => std::io::Error::other(other.to_string()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_from_path_accepts_one_way_to_write_each_name() {
        for name in [
            EntryName::Description,
            EntryName::SensorValues,
            EntryName::Metadata,
            EntryName::Snapshot(1),
            EntryName::Snapshot(LAST_SNAPSHOT),
            EntryName::State,
        ] {
            assert_eq!(EntryName::from_path(name.path().as_bytes()), Some(name));
        }
        for path in [
            "",
            "Project.toml",
            "/edits.toml",
            "../edits.toml",
            "snapshots/",
            "snapshots/0000.toml",
            "snapshots/1.toml",
            "snapshots/00001.toml",
            "snapshots/10000.toml",
            "snapshots/+001.toml",
            "snapshots\\0001.toml",
        ] {
            assert_eq!(EntryName::from_path(path.as_bytes()), None, "{path}");
        }
        assert_eq!(EntryName::from_path(b"\xff"), None);
    }

    #[test]
    fn test_order_is_that_of_the_format() {
        let order = [
            EntryName::Description,
            EntryName::SensorValues,
            EntryName::Metadata,
            EntryName::Snapshot(1),
            EntryName::Snapshot(2),
            EntryName::State,
        ];
        assert!(order.is_sorted());
    }

    /// A file whose reading fails as if its disk had gone.
    struct Gone;

    impl ReaderAt for Gone {
        fn read_at(&self, _: &mut [u8], _: u64) -> std::io::Result<usize> {
            Err(IoErrorKind::PermissionDenied.into())
        }
    }

    #[test]
    fn test_open_tells_the_system_s_errors_from_damage() {
        let result = Archive::open(Gone, 1000).map(|_| ());
        assert!(matches!(result, Err(ProjectError::Read(_))), "{result:?}");
        let result = Archive::open(Gone, MAX_FILE_BYTES + 1).map(|_| ());
        assert!(matches!(result, Err(ProjectError::TooMuch(_))));
    }
}
