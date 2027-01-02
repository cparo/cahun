//! Text from files, made safe to show.

/// This text on one line, with a sign in place of what cannot be shown.
pub fn printable(text: &str) -> String {
    let shown = text.chars().map(|letter| {
        // Those that change the direction of the text could make a name look like another.
        let turns = matches!(letter, '\u{61c}' | '\u{200e}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
        if letter.is_control() || turns || matches!(letter, '\u{2028}' | '\u{2029}') {
            char::REPLACEMENT_CHARACTER
        } else {
            letter
        }
    });
    shown.collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_printable_shows_one_line_that_reads_one_way() {
        assert_eq!(printable("Café, 夜 😀"), "Café, 夜 😀");
        assert_eq!(
            printable("a\nb\t\u{1b}[2J\u{202e}c\u{61c}\u{2028}"),
            "a\u{fffd}b\u{fffd}\u{fffd}[2J\u{fffd}c\u{fffd}\u{fffd}"
        );
    }
}
