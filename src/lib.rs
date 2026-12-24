//! Groups log lines that differ only in numbers or ids.

use std::collections::HashMap;

/// Replaces every word part that contains a digit with `#`, so similar lines become equal.
pub fn pattern(line: &str) -> String {
    let mut out = String::new();
    let mut word = String::new();
    for c in line.trim().chars().chain([' ']) {
        if c.is_alphanumeric() {
            word.push(c);
            continue;
        }
        if word.contains(|c: char| c.is_ascii_digit()) {
            out.push('#');
        } else {
            out.push_str(&word);
        }
        word.clear();
        out.push(c);
    }
    out.trim_end().to_string()
}

/// Counts lines per pattern, most frequent first; ties are sorted by pattern.
pub fn tally<'a>(lines: impl IntoIterator<Item = &'a str>) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();
    for line in lines.into_iter().filter(|l| !l.trim().is_empty()) {
        *counts.entry(pattern(line)).or_default() += 1;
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
    fn similar_lines_are_counted_together() {
        let rows = tally(["error 1", "ok", "error 2", ""]);
        assert_eq!(rows, [("error #".to_string(), 2), ("ok".to_string(), 1)]);
    }
}
