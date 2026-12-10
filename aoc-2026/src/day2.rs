#[derive(Debug, Copy, Clone, Eq, PartialEq, PartialOrd, Ord)]
enum Waypoint {
    RED = 0,
    ORANGE,
    YELLOW,
    GREEN,
    BLUE,
    VIOLET,
}
impl From<char> for Waypoint {
    fn from(c: char) -> Self {
        match c {
            'r' => Self::RED,
            'o' => Self::ORANGE,
            'y' => Self::YELLOW,
            'g' => Self::GREEN,
            'b' => Self::BLUE,
            'v' => Self::VIOLET,
            _ => panic!("invalid char!"),
        }
    }
}
impl Waypoint {
    /// Returns distance from this waypoint to the next `o` waypoint.
    fn dist(&self, o: &Waypoint) -> u8 {
        if o == self {
            return 6;
        }
        let o = *o as u8;
        let s = *self as u8;
        if o < s { (o + 6) - s } else { o - s }
    }
}

type Input = Vec<Waypoint>;
#[aoc_generator(day2)]
fn parse(input: &str) -> Input {
    input.chars().map(Waypoint::from).collect()
}

#[aoc(day2, part1)]
fn part1(input: &Input) -> u64 {
    let mut cur = Waypoint::RED;
    let mut dist: u64 = 0;
    for next in input {
        dist += cur.dist(next) as u64;
        cur = *next;
    }
    dist
}

#[aoc(day2, part2)]
fn part2(input: &Input) -> u64 {
    let mut rem = input.clone();
    rem.sort();
    let mut cur = Waypoint::RED;
    let mut dist: u64 = 0;
    while !rem.is_empty() {
        let i = rem.iter().enumerate().max_by_key(|(_, o)| cur.dist(o)).map(|(i, _)| i).unwrap();
        let next = rem.remove(i);
        dist += cur.dist(&next) as u64;
        cur = next;
    }
    dist
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn part1_1() {
        assert_eq!(super::part1(&parse("obbvb")), 16);
    }
    #[test]
    fn part1_2() {
        assert_eq!(super::part1(&parse("roygbv")), 11);
    }
    #[test]
    fn part1_3() {
        assert_eq!(super::part1(&parse("vbgyor")), 30);
    }
    #[test]
    fn part1_4() {
        assert_eq!(super::part1(&parse("vvvvvv")), 35);
    }

    #[test]
    fn part2_1() {
        assert_eq!(super::part2(&parse("rybryb")), 32);
    }
    #[test]
    fn part2_2() {
        assert_eq!(super::part2(&parse("vrvbvg")), 33);
    }
    #[test]
    fn part2_3() {
        assert_eq!(super::part2(&parse("groovyyoyo")), 55);
    }
    #[test]
    fn part2_4() {
        assert_eq!(super::part2(&parse("roygbvroygbvroygbv")), 103);
    }
}
