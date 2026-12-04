use grid::Grid;

type Input = Grid<bool>;
#[aoc_generator(day3)]
fn parse(input: &str) -> Input {
    input.lines().map(|l| l.chars().map(|c| c == '#').collect()).collect::<Vec<_>>().into()
}

#[aoc(day3, part1)]
fn part1(input: &Input) -> u64 {
    assert!(!input.is_empty());
    let mut count = 0;
    for y in 0..(input.rows() - 1) {
        for x in 0..(input.cols() - 1) {
            if !input.get(y, x).unwrap() {
                continue;
            };
            // Try each size of s while there's still space
            let max = (input.cols() - x).min(input.rows() - y);
            for s in 1..max {
                if *input.get(y, x + s).unwrap() // top-right
                    && *input.get( y + s, x).unwrap() // bottom-left
                    && *input.get(y + s, x + s).unwrap()
                // bottom-right
                {
                    count += 1;
                }
            }
        }
    }
    count
}

/// (grid[x + rot, y] && grid[x + size, y + rot] && grid[x, y + size - rot] && grid[x + size - rot, y + size])
#[aoc(day3, part2)]
fn part2(input: &Input) -> u64 {
    assert!(!input.is_empty());
    let mut count = 0;
    for y in 0..input.rows() {
        for x in 0..input.cols() {
            if !input.get(y, x).unwrap() {
                continue;
            };
            for dx in 1..(input.cols() - x) {
                for dy in 0..(input.rows() - y).min(x + 1) {
                    if *input.get(y + dy, x + dx).unwrap_or(&false)
                        && *input.get(y + dy + dx, x + dx - dy).unwrap_or(&false)
                        && *input.get(y + dx, x - dy).unwrap_or(&false)
                    {
                        count += 1;
                    }
                }
            }
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1_1() {
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(part1(&parse(input)), 1);
    }
    #[test]
    fn test_part1_2() {
        const INPUT: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
        assert_eq!(part1(&parse(INPUT)), 2);
    }
    #[test]
    fn test_part1_3() {
        const INPUT: &str = "#.#.#
.....
#.#.#
.....
#.#.#";
        assert_eq!(part1(&parse(INPUT)), 5);
    }
    #[test]
    fn test_part1_4() {
        const INPUT: &str = "#####
#####
#####
#####
#####";
        assert_eq!(part1(&parse(INPUT)), 30);
    }

    #[test]
    fn test_part2_1() {
        let input = "#...#
.....
.....
.....
#...#";
        assert_eq!(part2(&parse(input)), 1);
    }
    #[test]
    fn test_part2_2() {
        const INPUT: &str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
        assert_eq!(part2(&parse(INPUT)), 6);
    }
    #[test]
    fn test_part2_3() {
        const INPUT: &str = "#.###
.##.#
##.##
.#.#.
.##.#";
        assert_eq!(part2(&parse(INPUT)), 5);
    }
    #[test]
    fn test_part2_4() {
        const INPUT: &str = "#######
#######
#######
#######
#######
#######
#######";
        assert_eq!(part2(&parse(INPUT)), 196);
    }
}
