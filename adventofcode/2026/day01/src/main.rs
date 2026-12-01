use std::env;
use std::fs;
use std::collections::HashMap;

fn main() {
    let filename = env::args()
        .nth(1)
        .expect("Usage: cargo run -- <filename>");

    let contents = fs::read_to_string(&filename)
        .unwrap_or_else(|_| panic!("Failed to read {}", filename));

    let numbers: Vec<i64> = contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().parse().expect("Invalid integer in input"))
        .collect();

    let sorted = group_and_sort(&numbers);
    let result = solve_part1(&sorted);
    println!("Result: {}", result);

    let result2 = solve_part2(&sorted);
    println!("Result2: {}", result2);
}

fn group_and_sort(input: &[i64]) -> Vec<(i64, usize)> {
    let mut counts = HashMap::new();
    for &num in input {
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut sorted: Vec<(i64, usize)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| b.0.cmp(&a.0)));
    sorted
}

fn solve_part1(sorted: &[(i64, usize)]) -> i64 {
    sorted
        .iter()
        .take(3)
        .map(|&(num, _count)| num)
        .product()
}

fn solve_part2(sorted: &[(i64, usize)]) -> i64 {
    sorted
        .iter()
        .rev()
        .take(3)
        .map(|&(num, _count)| num)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_part1() {
        let sorted_sample = vec![(10, 3), (20, 2), (30, 1)];
        assert_eq!(solve_part1(&sorted_sample), 10*20*30);
    }

    #[test]
    fn test_solve_part2() {
        let sorted_sample = vec![(10, 3), (20, 2), (30, 1)];
        assert_eq!(solve_part1(&sorted_sample), 10*20*30);
    }
}
