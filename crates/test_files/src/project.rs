//! Changing the text in a project as somebody does by hand, without the crate that writes projects.

/// This project with `old` replaced by `new`, which is as long, in the one place where the entry with this name has it. The
/// checksum of the entry is made right again, as the file would be damaged otherwise. `None` if that cannot be done.
pub fn altered(file: &[u8], entry: &str, old: &str, new: &str) -> Option<Vec<u8>> {
    // What the end of the archive says about the entry: its checksum and size, where it begins, and its name.
    let listed = (0..file.len()).find(|at| {
        let record = &file[*at..];
        record.starts_with(b"PK\x01\x02")
            && record.get(46..46 + entry.len()) == Some(entry.as_bytes())
            && number(record, 28, 2) == Some(entry.len())
    })?;
    let record = &file[listed..];
    let (size, start) = (number(record, 24, 4)?, number(record, 42, 4)?);
    let header = file.get(start..)?;
    let text = start + 30 + number(header, 26, 2)? + number(header, 28, 2)?;
    let content = std::str::from_utf8(file.get(text..text + size)?).ok()?;
    if old.len() != new.len() || content.matches(old).count() != 1 {
        return None;
    }
    let changed = content.replace(old, new);
    let [before, after] = [content, &changed].map(|text| crc32(text.as_bytes()).to_le_bytes());
    let mut file = file.to_vec();
    file[text..text + size].copy_from_slice(changed.as_bytes());
    file[listed + 16..listed + 20].copy_from_slice(&after);
    // It is also in front of the entry, or right behind it with or without a signature.
    for at in [start + 14, text + size, text + size + 4] {
        if file.get(at..at + 4) == Some(&before) {
            file[at..at + 4].copy_from_slice(&after);
        }
    }
    Some(file)
}

/// The number with so many bytes there.
fn number(bytes: &[u8], at: usize, length: usize) -> Option<usize> {
    let bytes = bytes.get(at..at + length)?;
    let add = |sum, byte: &u8| sum << 8 | usize::from(*byte);
    Some(bytes.iter().rev().fold(0, add))
}

/// The checksum that archives have.
fn crc32(content: &[u8]) -> u32 {
    !content.iter().fold(u32::MAX, |sum, byte| {
        (0..8).fold(sum ^ u32::from(*byte), |sum, _| {
            (sum >> 1) ^ (0xedb8_8320 & (sum & 1).wrapping_neg())
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_crc32_is_the_one_of_archives() {
        assert_eq!(crc32(b"123456789"), 0xcbf4_3926);
    }

    #[test]
    fn test_altered_refuses_what_is_no_archive() {
        assert_eq!(altered(b"", "a", "b", "c"), None);
        assert_eq!(altered(b"PK\x01\x02", "a", "b", "c"), None);
    }
}
