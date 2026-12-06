use std::fs;

fn load(filename: &str) -> String {
    fs::read_to_string(filename)
        .unwrap_or_else(|e| panic!("failed to read {filename}: {e}"))
        .trim()
        .to_string()
}

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn waypoints_distance(from: char, to: char) -> i32 {
    let position = |c: char| {
        WAYPOINTS
            .iter()
            .position(|&w| w == c)
            .unwrap_or_else(|| panic!("invalid waypoint: {c}"))
    };
    let len = WAYPOINTS.len();
    let steps = (position(to) + len - position(from)) % len;
    if steps == 0 {
        len as i32
    } else {
        steps as i32
    }
}

fn distance(input: &str) -> i32 {
    std::iter::once(WAYPOINTS[0])
        .chain(input.chars())
        .zip(input.chars())
        .map(|(from, to)| waypoints_distance(from, to))
        .sum()
}

fn rearrange(input: &str) -> (String, i32) {
    let mut bag: Vec<char> = input.chars().collect();
    let mut current = WAYPOINTS[0];
    let mut result = String::with_capacity(input.len());

    while !bag.is_empty() {
        let (index, &next) = bag
            .iter()
            .enumerate()
            .max_by_key(|&(_, &c)| waypoints_distance(current, c))
            .unwrap();
        bag.remove(index);
        result.push(next);
        current = next;
    }

    let total = distance(&result);
    (result, total)
}

fn main() {
    let input = load("input.txt");
    println!("{}", input);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn waypoints_distance_next_char() {
        assert_eq!(waypoints_distance('r', 'o'), 1);
    }

    #[test]
    fn waypoints_distance_forward_to_end() {
        assert_eq!(waypoints_distance('r', 'v'), 5);
    }

    #[test]
    fn waypoints_distance_wraps_around() {
        assert_eq!(waypoints_distance('v', 'r'), 1);
        assert_eq!(waypoints_distance('v', 'b'), 5);
    }

    #[test]
    fn waypoints_distance_same_char_is_full_loop() {
        assert_eq!(waypoints_distance('v', 'v'), 6);
    }

    #[test]
    #[should_panic(expected = "invalid waypoint: x")]
    fn waypoints_distance_panics_on_invalid_source() {
        waypoints_distance('x', 'r');
    }

    #[test]
    #[should_panic(expected = "invalid waypoint: x")]
    fn waypoints_distance_panics_on_invalid_target() {
        waypoints_distance('r', 'x');
    }

    #[test]
    fn distance_of_empty_string_is_zero() {
        assert_eq!(distance(""), 0);
    }

    #[test]
    fn distance_of_input_file() {
        let input = load("input.txt");
        assert_eq!(distance(&input), 3790);
    }

    #[test]
    fn rearrange_rybryb() {
        assert_eq!(rearrange("rybryb"), ("rrbbyy".to_string(), 32));
    }

    #[test]
    fn rearrange_vrvbvg() {
        assert_eq!(rearrange("vrvbvg"), ("rvvvbg".to_string(), 33));
    }

    #[test]
    fn rearrange_groovyyoyo_distance() {
        assert_eq!(rearrange("groovyyoyo").1, 55);
    }

    #[test]
    fn rearrange_roygbv_x3_distance() {
        assert_eq!(rearrange("roygbvroygbvroygbv").1, 103);
    }

    #[test]
    fn rearrange_input_file_distance() {
        let input = load("input.txt");
        assert_eq!(rearrange(&input).1, 6409);
    }

    #[test]
    fn distance_roygbv() {
        assert_eq!(distance("roygbv"), 11);
    }

    #[test]
    fn distance_vbgyor() {
        assert_eq!(distance("vbgyor"), 30);
    }

    #[test]
    fn distance_vvvvvv() {
        assert_eq!(distance("vvvvvv"), 35);
    }
}
