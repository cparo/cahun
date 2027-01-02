//! Reads camera raw files, starting with those of the Fujifilm X-E3. Raw files are never modified.
//!
//! [`read_metadata`] reads what the file says about the photo, [`read_sensor_values`] the photo
//! itself, and [`read_photo`] both. Modules:
//!
//! - `raf`: Fujifilm's raw file container, which holds everything else.
//! - `jpeg`: the metadata of the preview embedded in it.
//! - `tiff`: the tagged directories inside both.
//! - `tags`: the names of the fields they hold.
//! - `sensor`: the sensor values, and the fields and camera facts needed to use them.
//! - `reader`: bounds-checked access to the file, and the record of which bytes were accounted for.

#![forbid(unsafe_code)]

mod error;
mod jpeg;
mod raf;
mod reader;
mod sensor;
mod tags;
mod tiff;

use std::fs::File;
use std::io::Read;
use std::path::Path;

use editor_core::metadata::Metadata;
use editor_core::sensor::SensorValues;

pub use error::RawError;
#[cfg(test)]
use test_files::raw as test_file;

/// The largest file that is read, to keep memory use bounded. An X-E3 raw file is about 50 MB.
const MAX_FILE_BYTES: u64 = 1 << 30;

/// Reads all the metadata of the raw file at `path`: its own headers, the camera maker's fields,
/// and the metadata of the images embedded in it.
///
/// Fields that are not understood are included without a name, and so are bytes that no header accounts for.
/// Every value is whole. The pictures in the embedded images are left out.
///
/// # Errors
///
/// When the file cannot be read, is not a supported raw file, or is damaged. Damaged metadata is
/// never returned in part, so that an incomplete list cannot be taken for a complete one.
pub fn read_metadata(path: &Path) -> Result<Metadata, RawError> {
    raf::read_metadata(&load(path)?)
}

/// Reads the sensor values of the raw file at `path`, and what is needed to develop them.
///
/// # Errors
///
/// When the file cannot be read, is compressed, comes from a camera that is not supported, or is
/// damaged.
pub fn read_sensor_values(path: &Path) -> Result<SensorValues, RawError> {
    raf::read_sensor_values(&load(path)?)
}

/// Reads both at once, so that they are of the same photo even if the file is replaced. Damage to the
/// metadata does not keep the photo from being read.
///
/// # Errors
///
/// Those of [`read_sensor_values`]. Within the result, those of [`read_metadata`].
pub fn read_photo(path: &Path) -> Result<(SensorValues, Result<Metadata, RawError>), RawError> {
    let file = load(path)?;
    Ok((raf::read_sensor_values(&file)?, raf::read_metadata(&file)))
}

/// The whole content of the raw file at `path`.
fn load(path: &Path) -> Result<Vec<u8>, RawError> {
    // Checked before opening, which would wait forever on a named pipe.
    if !std::fs::metadata(path).map_err(RawError::Read)?.is_file() {
        return Err(RawError::NotAFile);
    }
    let mut file = File::open(path).map_err(RawError::Read)?;
    let mut data = Vec::new();
    file.by_ref()
        .take(raf::MAGIC.len() as u64)
        .read_to_end(&mut data)
        .map_err(RawError::Read)?;
    if data != raf::MAGIC {
        return Err(RawError::NotSupported);
    }
    file.take(MAX_FILE_BYTES)
        .read_to_end(&mut data)
        .map_err(RawError::Read)?;
    if data.len() as u64 > MAX_FILE_BYTES {
        return Err(RawError::TooLarge);
    }
    Ok(data)
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    #[test]
    fn test_read_metadata_leaves_the_file_unchanged() -> Result<(), Box<dyn Error>> {
        let path =
            std::env::temp_dir().join(format!("cahun-raw-import-{}.raf", std::process::id()));
        let original = test_file::raf();
        std::fs::write(&path, &original)?;
        let result = read_metadata(&path);
        let after = std::fs::read(&path)?;
        std::fs::remove_file(&path)?;
        assert_eq!(result?, raf::read_metadata(&original)?);
        assert_eq!(after, original);
        Ok(())
    }

    #[test]
    fn test_read_sensor_values_leaves_the_file_unchanged() -> Result<(), Box<dyn Error>> {
        let path = std::env::temp_dir().join(format!("cahun-sensor-{}.raf", std::process::id()));
        let original = test_file::raf();
        std::fs::write(&path, &original)?;
        let result = read_sensor_values(&path);
        let after = std::fs::read(&path)?;
        std::fs::remove_file(&path)?;
        assert_eq!(result?, raf::read_sensor_values(&original)?);
        assert_eq!(after, original);
        Ok(())
    }

    #[test]
    fn test_read_photo_reads_both_and_leaves_the_file_unchanged() -> Result<(), Box<dyn Error>> {
        let path = std::env::temp_dir().join(format!("cahun-photo-{}.raf", std::process::id()));
        let original = test_file::raf();
        std::fs::write(&path, &original)?;
        let result = read_photo(&path);
        let after = std::fs::read(&path)?;
        std::fs::remove_file(&path)?;
        let (sensor, metadata) = result?;
        assert_eq!(sensor, raf::read_sensor_values(&original)?);
        assert_eq!(metadata?, raf::read_metadata(&original)?);
        assert_eq!(after, original);
        Ok(())
    }

    #[test]
    fn test_read_metadata_rejects_other_files() {
        let source = Path::new(env!("CARGO_MANIFEST_DIR"));
        assert!(matches!(
            read_metadata(&source.join("Cargo.toml")),
            Err(RawError::NotSupported)
        ));
        assert!(matches!(read_metadata(source), Err(RawError::NotAFile)));
        assert!(matches!(
            read_metadata(&source.join("missing.raf")),
            Err(RawError::Read(_))
        ));
    }
}
