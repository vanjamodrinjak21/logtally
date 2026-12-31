//! Groups log lines that differ only in numbers or ids.

use std::collections::HashMap;

/// Shortest run of hex letters that is treated as an id even without digits (e.g. `deadbeef`).
const MIN_HEX_ID_LEN: usize = 8;

/// True for a long word made only of hex digits, such as `deadbeef`.
fn is_hex_id(word: &str) -> bool {
    word.len() >= MIN_HEX_ID_LEN && word.chars().all(|c| c.is_ascii_hexdigit())
}

/// Replaces every word part that contains a digit, or is a long hex id, with `#`,
/// so similar lines become equal.
pub fn pattern(line: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    for c in line.trim().chars().chain([' ']) {
        if c.is_alphanumeric() {
            word.push(c);
            continue;
        }
        if word.contains(|c: char| c.is_ascii_digit()) || is_hex_id(&word) {
            out.push('#');
        } else {
            out.push_str(&word);
        }
        word.clear();
        out.push(c);
    }
    out.trim_end().to_string()
}

/// Removes ANSI CSI escape sequences (e.g. colour codes like `\x1b[31m`) from a line.
pub fn strip_ansi(line: &str) -> String {
    let mut out = String::with_capacity(line.len());
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\x1b' {
            out.push(c);
            continue;
        }
        if chars.peek() == Some(&'[') {
            chars.next();
            // Parameter and intermediate bytes, then one final byte in 0x40..=0x7E.
            while let Some(&next) = chars.peek() {
                chars.next();
                if ('\x40'..='\x7e').contains(&next) {
                    break;
                }
            }
        }
    }
    out
}

/// Counts lines per pattern, most frequent first; ties are sorted by pattern.
/// ANSI colour codes are removed before grouping.
pub fn tally<'a>(lines: impl IntoIterator<Item = &'a str>) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for line in lines
        .into_iter()
        .map(strip_ansi)
        .filter(|l| !l.trim().is_empty())
    {
        *counts.entry(pattern(&line)).or_default() += 1;
    }
    let mut rows: Vec<_> = counts.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_and_ids_become_placeholders() {
        assert_eq!(pattern("GET /user/42 took 13ms"), "GET /user/# took #");
        assert_eq!(pattern("no digits here"), "no digits here");
    }

    #[test]
    fn long_hex_ids_without_digits_become_placeholders() {
        assert_eq!(pattern("deadbeef"), "#");
        assert_eq!(pattern("session deadbeef ended"), "session # ended");
        assert_eq!(pattern("trace CAFEBABE_x"), "trace #_x");
        // Short hex words and long non-hex words are left alone.
        assert_eq!(pattern("facade"), "facade");
        assert_eq!(pattern("introduction"), "introduction");
    }

    #[test]
    fn similar_lines_are_counted_together() {
        let rows = tally(["error 1", "ok", "error 2", ""]);
        assert_eq!(rows, [("error #".to_string(), 2), ("ok".to_string(), 1)]);
    }

    #[test]
    fn ansi_colour_codes_are_removed_before_grouping() {
        assert_eq!(strip_ansi("\x1b[31merror 1\x1b[0m"), "error 1");
        assert_eq!(strip_ansi("\x1b[1;32mok\x1b[m"), "ok");
        let rows = tally(["\x1b[31merror 1\x1b[0m", "error 2", "\x1b[32m\x1b[0m"]);
        assert_eq!(rows, [("error #".to_string(), 2)]);
    }
}
