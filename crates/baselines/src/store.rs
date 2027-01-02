//! The format of baseline files, which keeps every bit of an output.
//!
//! A file holds [`MAGIC`], the kind of output (0 for Oklab, 1 for exported) in one byte, and the width and the
//! height as 32-bit numbers. Then come the three numbers of each pixel, row by row from the top left: 32-bit
//! floating-point numbers for Oklab, and 16-bit whole numbers for an exported image. All are little-endian.
//!
//! Nothing is compressed, since no compression method has been cleared of patents (ADR-0078).

use std::io::ErrorKind;
use std::path::Path;

use crate::error::BaselineError;
use crate::output::{Kind, Output};

/// What every baseline file starts with. The digit is the version of the format.
const MAGIC: &[u8] = b"CAHUNBL1";

/// Stores an output.
pub fn write(output: &Output) -> Vec<u8> {
    let (width, pixels) = (output.width, &output.pixels);
    let mut file = MAGIC.to_vec();
    file.push(match output.kind {
        Kind::Oklab => 0,
        Kind::Exported => 1,
    });
    for side in [width, pixels.len() / width] {
        file.extend((side as u32).to_le_bytes());
    }
    let size = number_size(output.kind);
    for number in pixels.iter().flatten() {
        file.extend(&number.to_le_bytes()[..size]);
    }
    file
}

/// Reads what [`write`] stored. `None` if the file is damaged.
pub fn read(file: &[u8]) -> Option<Output> {
    let (kind, rest) = file.strip_prefix(MAGIC)?.split_first()?;
    let kind = match kind {
        0 => Kind::Oklab,
        1 => Kind::Exported,
        _ => return None,
    };
    let (width, rest) = rest.split_first_chunk::<4>()?;
    let (height, numbers) = rest.split_first_chunk::<4>()?;
    let [width, height] = [width, height].map(|side| u32::from_le_bytes(*side) as usize);
    let size = number_size(kind);
    let length = width.checked_mul(height)?.checked_mul(3 * size)?;
    if length == 0 || length != numbers.len() {
        return None;
    }
    let number = |bytes: &[u8]| {
        let add = |sum: u32, byte: &u8| (sum << 8) | u32::from(*byte);
        bytes.iter().rev().fold(0, add)
    };
    let pixels = numbers.chunks_exact(3 * size);
    let pixels = pixels.map(|pixel| [0, 1, 2].map(|at| number(&pixel[at * size..][..size])));
    Some(Output {
        kind,
        width,
        pixels: pixels.collect(),
    })
}

/// Reads the baseline at `path`, or gives `None` if there is no such file.
pub fn read_if_any(path: &Path) -> Result<Option<Output>, BaselineError> {
    match std::fs::read(path) {
        Ok(file) => read(&file).map(Some).ok_or(BaselineError::Damaged),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// The bytes that one number takes.
fn number_size(kind: Kind) -> usize {
    match kind {
        Kind::Oklab => 4,
        Kind::Exported => 2,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An output of 4 x 3 pixels with these numbers again and again.
    fn output(kind: Kind, numbers: &[u32]) -> Output {
        let number = |at: usize| numbers[at % numbers.len()];
        Output {
            kind,
            width: 4,
            pixels: (0..12)
                .map(|at| [0, 1, 2].map(|i| number(3 * at + i)))
                .collect(),
        }
    }

    #[test]
    fn test_read_gives_back_every_bit() {
        let odd = [
            0.0,
            -0.0,
            0.1,
            -1.5,
            f32::NAN,
            -f32::NAN,
            f32::INFINITY,
            f32::MAX,
            1e-45,
        ];
        for output in [
            output(Kind::Oklab, &odd.map(f32::to_bits)),
            output(Kind::Exported, &[0, 1, 255, 256, 65_535]),
        ] {
            assert_eq!(read(&write(&output)), Some(output));
        }
    }

    #[test]
    fn test_read_rejects_damaged_files() {
        let file = write(&output(Kind::Exported, &[7, 300]));
        for length in 0..file.len() {
            assert_eq!(read(&file[..length]), None, "{length}");
        }
        assert_eq!(read(&[&file[..], &[0]].concat()), None);
        // The magic, the kind, and a side.
        for at in [0, MAGIC.len(), MAGIC.len() + 1, MAGIC.len() + 5] {
            let mut damaged = file.clone();
            damaged[at] ^= 0x81;
            assert_eq!(read(&damaged), None, "{at}");
        }
        for (width, height) in [(0, 0), (0, 5), (u32::MAX, u32::MAX)] {
            let sides = [width.to_le_bytes(), height.to_le_bytes()].concat();
            assert_eq!(read(&[MAGIC, &[0], &sides].concat()), None);
        }
    }
}
