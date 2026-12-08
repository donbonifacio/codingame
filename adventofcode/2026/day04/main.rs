use std::cmp::Reverse;

const COLORS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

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

fn matches_start(bag: &str, entry: &str) -> bool {
    bag.bytes()
        .zip(entry.bytes())
        .all(|(b, e)| b == e || b == b'?')
}

// Some(full repetitions) if the entry repeated covers the whole barcode, None otherwise.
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

fn instructions(barcode: &str) -> i32 {
    best_entry(barcode).0.len() as i32
}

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
    fn sums_instructions_in_input_file() {
        let input = std::fs::read_to_string("input.txt").expect("failed to read input.txt");
        assert_eq!(total_instructions(input.trim()), 7936);
    }
}
