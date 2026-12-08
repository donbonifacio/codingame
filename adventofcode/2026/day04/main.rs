//! A barcode is a string of colors (r, o, y, g, b, v) where '?' is a wildcard.
//! `instructions` returns the length of the shortest entry (a prefix of the barcode,
//! wildcards filled in) that, repeated, covers the whole barcode; the last repetition
//! may be cut short. Two implementations exist and agree on every tested barcode.
//!
//! 1. Expansion (test-only reference: `best_entry`, `expand_wildcards`, `instruction_matches`)
//!    - Take every prefix of the barcode and expand each '?' into all 6 colors.
//!    - For each concrete entry, strip it from the start of the barcode repeatedly
//!      (a '?' in the barcode matches any color). A shorter leftover must be a prefix
//!      of the entry, otherwise the entry is rejected.
//!    - The score is the number of full repetitions; the highest wins, ties go to the
//!      shorter entry.
//!    - Speed: 6^k entries per prefix, with k the number of '?'. Per-line input.txt
//!      (lines up to 8 chars) took ~45s in a debug build. The joined barcode of
//!      `expanded_total_instructions` has dozens of '?', so it would never finish.
//!
//! 2. Residue groups (`instructions`, `covers`)
//!    - Lay the barcode out in rows of width L; column `i % L` is one slot of the entry.
//!      A length L works when each column holds at most one distinct color ('?' fits
//!      anywhere), and then the entry is simply the color of each column.
//!    - More repetitions means a shorter entry, so the first L from 1 upwards that
//!      works is the answer.
//!    - Speed: O(n^2) per barcode, no allocation. The whole test suite, including both
//!      input.txt runs, takes ~0.16s.

#[cfg(test)]
use std::cmp::Reverse;

#[cfg(test)]
const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

#[cfg(test)]
fn expand_wildcards(entry: &str) -> Vec<String> {
    let mut entries = vec![String::new()];

    for c in entry.chars() {
        if c == '?' {
            entries = entries
                .iter()
                .flat_map(|prefix| COLORS.iter().map(move |color| format!("{prefix}{color}")))
                .collect();
        } else {
            entries.iter_mut().for_each(|prefix| prefix.push(c));
        }
    }

    entries
}

#[cfg(test)]
fn matches_start(bag: &str, entry: &str) -> bool {
    bag.bytes()
        .zip(entry.bytes())
        .all(|(b, e)| b == e || b == b'?')
}

// Some(full repetitions) if the entry repeated covers the whole barcode, None otherwise.
#[cfg(test)]
fn instruction_matches(barcode: &str, entry: &str) -> Option<i32> {
    let mut bag = barcode;
    let mut count = 0;

    loop {
        if bag.len() < entry.len() {
            return matches_start(bag, entry).then_some(count);
        }
        if !matches_start(bag, entry) {
            return None;
        }
        bag = &bag[entry.len()..];
        count += 1;
    }
}

// An entry of this length covers the barcode when every position group (i % len)
// holds at most one distinct color; '?' fits anywhere.
fn covers(barcode: &[u8], len: usize) -> bool {
    (0..len).all(|slot| {
        let mut colors = barcode
            .iter()
            .skip(slot)
            .step_by(len)
            .filter(|&&c| c != b'?');
        match colors.next() {
            None => true,
            Some(first) => colors.all(|c| c == first),
        }
    })
}

// Fewer repetitions never beat more, so the shortest covering entry wins.
fn instructions(barcode: &str) -> i32 {
    let barcode = barcode.as_bytes();
    (1..=barcode.len())
        .find(|&len| covers(barcode, len))
        .unwrap_or(0) as i32
}

#[cfg(test)]
fn best_entry(barcode: &str) -> (String, i32) {
    (1..=barcode.len())
        .flat_map(|len| expand_wildcards(&barcode[..len]))
        .filter_map(|entry| {
            let score = instruction_matches(barcode, &entry)?;
            Some((entry, score))
        })
        .max_by_key(|(entry, score)| (*score, Reverse(entry.len())))
        .unwrap_or_default()
}

fn total_instructions(input: &str) -> i32 {
    input.lines().map(instructions).sum()
}

fn expanded_total_instructions(input: &str) -> i32 {
    instructions(&input.lines().collect::<String>())
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_entry_matches() {
        assert_eq!(instruction_matches("rgbrgbrgbr", "rgb"), Some(3));
        assert_eq!(instruction_matches("rgbrgbrgbr", "r"), None);
        assert_eq!(instruction_matches("?rv", "vr"), Some(1));
    }

    #[test]
    fn counts_instructions() {
        assert_eq!(instructions("rgbrgbrgbr"), 3);
    }

    #[test]
    fn finds_best_entry() {
        assert_eq!(best_entry("rgbrgbrgbr"), ("rgb".to_string(), 3));
    }

    #[test]
    fn counts_instructions_with_wildcard() {
        assert_eq!(instructions("?rv"), 2);
    }

    #[test]
    fn counts_instructions_with_many_wildcards() {
        assert_eq!(instructions("o??v???y"), 5);
    }

    #[test]
    fn counts_instructions_with_leading_wildcards() {
        assert_eq!(instructions("??bg?v??"), 4);
    }

    #[test]
    fn counts_instructions_with_mostly_wildcards() {
        assert_eq!(instructions("??b?????"), 1);
    }

    #[test]
    fn counts_instructions_with_only_wildcards() {
        assert_eq!(instructions("???"), 1);
    }

    #[test]
    fn sums_instructions_of_all_lines() {
        let input = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???";
        assert_eq!(total_instructions(input), 16);
    }

    #[test]
    fn matches_expansion_reference() {
        for barcode in [
            "rgbrgbrgbr", "?rv", "o??v???y", "??bg?v??", "??b?????", "???", "yy?v?o", "?y??v?or",
        ] {
            assert_eq!(
                instructions(barcode),
                best_entry(barcode).0.len() as i32,
                "{barcode}"
            );
        }
    }

    #[test]
    fn sums_expanded_instructions() {
        let input = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(expanded_total_instructions(input), 16);
    }

    #[test]
    fn sums_instructions_in_input_file() {
        let input = std::fs::read_to_string("input.txt").expect("failed to read input.txt");
        assert_eq!(total_instructions(input.trim()), 7936);
    }

    #[test]
    fn sums_expanded_instructions_in_input_file() {
        let input = std::fs::read_to_string("input.txt").expect("failed to read input.txt");
        assert_eq!(expanded_total_instructions(input.trim()), 1532);
    }
}
