use itertools::Itertools;

type Input = Vec<u64>;
#[aoc_generator(day1)]
fn parse(input: &str) -> Input {
    input.lines().map(|s| s.parse().unwrap()).collect()
}

#[aoc(day1, part1)]
fn part1(input: &Input) -> u64 {
    let c = input.iter().counts();
    c.iter().sorted_by_key(|&(_, &v)| v).rev().map(|(&k, _)| k).take(3).product()
}

#[aoc(day1, part2)]
fn part2(input: &Input) -> u64 {
    let c = input.iter().counts();
    c.iter().sorted_by_key(|&(_, &v)| v).map(|(&k, _)| k).take(3).product()
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
    #[test]
    fn part1() {
        assert_eq!(super::part1(&parse(INPUT)), 186276);
    }
    #[test]
    fn part2() {
        assert_eq!(super::part2(&parse(INPUT)), 193050);
    }
}
