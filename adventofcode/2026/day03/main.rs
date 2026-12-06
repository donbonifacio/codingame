struct Map {
    grid: Vec<Vec<u8>>,
}

impl Map {
    fn parse(input: &str) -> Map {
        Map {
            grid: input.lines().map(|line| line.bytes().collect()).collect(),
        }
    }

    fn is_wall(&self, x: usize, y: usize) -> bool {
        self.grid[y][x] == b'#'
    }

    fn wall_at(&self, x: isize, y: isize) -> bool {
        match (usize::try_from(x), usize::try_from(y)) {
            (Ok(x), Ok(y)) => self.grid.get(y).and_then(|row| row.get(x)) == Some(&b'#'),
            _ => false,
        }
    }
}

fn number_of_squares(map: &Map) -> i32 {
    let mut count = 0;

    for (y, row) in map.grid.iter().enumerate() {
        for x1 in 0..row.len() {
            if !map.is_wall(x1, y) {
                continue;
            }
            for x2 in (x1 + 1)..row.len() {
                if !map.is_wall(x2, y) {
                    continue;
                }
                let len = x2 - x1;
                if y + len < map.grid.len()
                    && map.is_wall(x1, y + len)
                    && map.is_wall(x2, y + len)
                {
                    count += 1;
                }
            }
        }
    }

    count
}

fn number_of_rotated_squares(map: &Map) -> i32 {
    let mut count = 0;

    for (y1, row) in map.grid.iter().enumerate() {
        for x1 in 0..row.len() {
            if !map.is_wall(x1, y1) {
                continue;
            }
            for y2 in (y1 + 1)..map.grid.len() {
                for x2 in x1..map.grid[y2].len() {
                    if !map.is_wall(x2, y2) {
                        continue;
                    }
                    let dx = (x2 - x1) as isize;
                    let dy = (y2 - y1) as isize;
                    let x3 = x1 as isize - dy;
                    let y3 = y1 as isize + dx;
                    if map.wall_at(x3, y3) && map.wall_at(x3 + dx, y3 + dy) {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

fn main() {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_single_square() {
        let map = Map::parse(
            "\
#...#
.....
.....
.....
#...#",
        );
        assert_eq!(number_of_squares(&map), 1);
    }

    #[test]
    fn counts_square_not_touching_the_border() {
        let map = Map::parse(
            "\
.#..#
.....
.....
.#..#
.....",
        );
        assert_eq!(number_of_squares(&map), 1);
    }

    #[test]
    fn counts_adjacent_square() {
        let map = Map::parse(
            "\
.....
.....
.##..
.##..
.....",
        );
        assert_eq!(number_of_squares(&map), 1);
    }

    #[test]
    fn counts_single_square_in_dense_map() {
        let map = Map::parse(
            "\
#.###
.##.#
##.##
.#.#.
.##.#",
        );
        assert_eq!(number_of_squares(&map), 1);
    }

    #[test]
    fn counts_two_nested_squares() {
        let map = Map::parse(
            "\
#..#
.##.
.##.
#..#",
        );
        assert_eq!(number_of_squares(&map), 2);
    }

    #[test]
    fn counts_two_squares_sharing_corners() {
        let map = Map::parse(
            "\
#...#
.....
..#.#
.....
#.#.#",
        );
        assert_eq!(number_of_squares(&map), 2);
    }

    #[test]
    fn counts_two_squares_in_larger_map() {
        let map = Map::parse(
            "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
        );
        assert_eq!(number_of_squares(&map), 2);
    }

    #[test]
    fn counts_two_squares_in_dense_map() {
        let map = Map::parse(
            "\
.##..
.##.#
.....
#.##.
..##.",
        );
        assert_eq!(number_of_squares(&map), 2);
    }

    #[test]
    fn counts_five_squares_in_lattice() {
        let map = Map::parse(
            "\
#.#.#
.....
#.#.#
.....
#.#.#",
        );
        assert_eq!(number_of_squares(&map), 5);
    }

    #[test]
    fn counts_thirty_squares_in_full_map() {
        let map = Map::parse(
            "\
#####
#####
#####
#####
#####",
        );
        assert_eq!(number_of_squares(&map), 30);
    }

    #[test]
    fn counts_single_rotated_square() {
        let map = Map::parse(
            "\
#...#
.....
.....
.....
#...#",
        );
        assert_eq!(number_of_rotated_squares(&map), 1);
    }

    #[test]
    fn counts_tilted_rotated_square() {
        let map = Map::parse(
            "\
.#...
....#
.....
#....
...#.",
        );
        assert_eq!(number_of_rotated_squares(&map), 1);
    }

    #[test]
    fn counts_diamond_rotated_square() {
        let map = Map::parse(
            "\
..#..
.....
#...#
.....
..#..",
        );
        assert_eq!(number_of_rotated_squares(&map), 1);
    }

    #[test]
    fn counts_steep_rotated_square() {
        let map = Map::parse(
            "\
....#..
.......
#......
.......
......#
.......
..#....",
        );
        assert_eq!(number_of_rotated_squares(&map), 1);
    }

    #[test]
    fn counts_six_rotated_squares_in_lattice() {
        let map = Map::parse(
            "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
        );
        assert_eq!(number_of_rotated_squares(&map), 6);
    }

    #[test]
    fn counts_six_rotated_squares_in_scattered_map() {
        let map = Map::parse(
            "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
        );
        assert_eq!(number_of_rotated_squares(&map), 6);
    }

    #[test]
    fn counts_five_rotated_squares_in_dense_map() {
        let map = Map::parse(
            "\
#.###
.##.#
##.##
.#.#.
.##.#",
        );
        assert_eq!(number_of_rotated_squares(&map), 5);
    }

    #[test]
    fn counts_196_rotated_squares_in_full_map() {
        let map = Map::parse(
            "\
#######
#######
#######
#######
#######
#######
#######",
        );
        assert_eq!(number_of_rotated_squares(&map), 196);
    }

    #[test]
    fn counts_squares_in_input_file() {
        let input = std::fs::read_to_string("input.txt").expect("failed to read input.txt");
        let map = Map::parse(input.trim());
        assert_eq!(number_of_squares(&map), 394);
    }

    #[test]
    fn counts_rotated_squares_in_input_file() {
        let input = std::fs::read_to_string("input.txt").expect("failed to read input.txt");
        let map = Map::parse(input.trim());
        assert_eq!(number_of_rotated_squares(&map), 1968);
    }
}
