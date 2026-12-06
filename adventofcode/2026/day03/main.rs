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
    fn counts_squares_in_input_file() {
        let input = std::fs::read_to_string("input.txt").expect("failed to read input.txt");
        let map = Map::parse(input.trim());
        assert_eq!(number_of_squares(&map), 394);
    }
}
