use std::collections::HashSet;

struct Map {
    grid: Vec<Vec<u8>>,
}

impl Map {
    fn parse(input: &str) -> Map {
        Map {
            grid: input.lines().map(|line| line.bytes().collect()).collect(),
        }
    }

    fn walls(&self) -> Vec<(isize, isize)> {
        self.grid
            .iter()
            .enumerate()
            .flat_map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .filter(|&(_, &cell)| cell == b'#')
                    .map(move |(x, _)| (x as isize, y as isize))
            })
            .collect()
    }
}

// Walls come in reading order, so the first wall of a square is its topmost one.
// From it, a downward vector (dx >= 0, dy > 0) to the second wall fixes the square:
// the other two corners are (x1 - dy, y1 + dx) and that point plus the vector.
fn count_squares(map: &Map, only_straight: bool) -> i32 {
    let walls = map.walls();
    let wall_set: HashSet<(isize, isize)> = walls.iter().copied().collect();
    let mut count = 0;

    for (i, &(x1, y1)) in walls.iter().enumerate() {
        for &(x2, y2) in &walls[i + 1..] {
            let (dx, dy) = (x2 - x1, y2 - y1);
            if dy == 0 || dx < 0 || (only_straight && dx != 0) {
                continue;
            }
            let (x3, y3) = (x1 - dy, y1 + dx);
            if wall_set.contains(&(x3, y3)) && wall_set.contains(&(x3 + dx, y3 + dy)) {
                count += 1;
            }
        }
    }

    count
}

fn number_of_squares(map: &Map) -> i32 {
    count_squares(map, true)
}

fn number_of_rotated_squares(map: &Map) -> i32 {
    count_squares(map, false)
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    type Case = (&'static str, &'static str, i32);

    fn check(cases: &[Case], count: fn(&Map) -> i32) {
        for &(name, grid, expected) in cases {
            assert_eq!(count(&Map::parse(grid)), expected, "{name}");
        }
    }

    fn input_map() -> Map {
        let input = std::fs::read_to_string("input.txt").expect("failed to read input.txt");
        Map::parse(input.trim())
    }

    const SQUARES: &[Case] = &[
        (
            "single square",
            "\
#...#
.....
.....
.....
#...#",
            1,
        ),
        (
            "square not touching the border",
            "\
.#..#
.....
.....
.#..#
.....",
            1,
        ),
        (
            "adjacent square",
            "\
.....
.....
.##..
.##..
.....",
            1,
        ),
        (
            "single square in dense map",
            "\
#.###
.##.#
##.##
.#.#.
.##.#",
            1,
        ),
        (
            "two nested squares",
            "\
#..#
.##.
.##.
#..#",
            2,
        ),
        (
            "two squares sharing corners",
            "\
#...#
.....
..#.#
.....
#.#.#",
            2,
        ),
        (
            "two squares in larger map",
            "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            2,
        ),
        (
            "two squares in dense map",
            "\
.##..
.##.#
.....
#.##.
..##.",
            2,
        ),
        (
            "five squares in lattice",
            "\
#.#.#
.....
#.#.#
.....
#.#.#",
            5,
        ),
        (
            "thirty squares in full map",
            "\
#####
#####
#####
#####
#####",
            30,
        ),
    ];

    const ROTATED_SQUARES: &[Case] = &[
        (
            "single straight square",
            "\
#...#
.....
.....
.....
#...#",
            1,
        ),
        (
            "tilted square",
            "\
.#...
....#
.....
#....
...#.",
            1,
        ),
        (
            "diamond",
            "\
..#..
.....
#...#
.....
..#..",
            1,
        ),
        (
            "steep tilted square",
            "\
....#..
.......
#......
.......
......#
.......
..#....",
            1,
        ),
        (
            "six squares in lattice",
            "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            6,
        ),
        (
            "six squares in scattered map",
            "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
            6,
        ),
        (
            "five squares in dense map",
            "\
#.###
.##.#
##.##
.#.#.
.##.#",
            5,
        ),
        (
            "196 squares in full map",
            "\
#######
#######
#######
#######
#######
#######
#######",
            196,
        ),
    ];

    #[test]
    fn counts_squares() {
        check(SQUARES, number_of_squares);
    }

    #[test]
    fn counts_rotated_squares() {
        check(ROTATED_SQUARES, number_of_rotated_squares);
    }

    #[test]
    fn counts_squares_in_input_file() {
        assert_eq!(number_of_squares(&input_map()), 394);
    }

    #[test]
    fn counts_rotated_squares_in_input_file() {
        assert_eq!(number_of_rotated_squares(&input_map()), 1968);
    }
}
