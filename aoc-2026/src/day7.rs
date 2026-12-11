use std::collections::HashMap;
use std::fmt::Display;
use std::rc::Rc;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct Point {
    x: i64,
    y: i64,
}
impl Display for Point {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}
impl Point {
    pub fn new(x: i64, y: i64) -> Self {
        Point { x, y }
    }

    pub fn add(&self, o: Point) -> Self {
        Point::new(self.x + o.x, self.y + o.y)
    }

    pub fn midpoint(&self, o: Point) -> Self {
        Point::new(self.x.midpoint(o.x), self.y.midpoint(o.y))
    }
}

type Name = Rc<str>;
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Location {
    Coord(Point),
    Relative(Point, Name),
    Midpoint(Name, Name),
}

type Input = HashMap<Name, Location>;
#[aoc_generator(day7)]
fn parse(input: &str) -> Input {
    let mut res = Input::default();
    for line in input.lines() {
        let (name, rest) = line.split_once(' ').unwrap();
        let name = name.into();
        let rest = rest.strip_prefix("is ").unwrap();
        let mut words = rest.split_whitespace();
        match words.next().unwrap() {
            "at" => {
                let (x, y) = words.next().unwrap().split_once(',').unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
                res.insert(name, Location::Coord(Point::new(x, y)));
            }
            "between" => {
                let a = words.next().unwrap().into();
                words.next().unwrap(); // skip 'and'
                let b = words.next().unwrap().into();
                res.insert(name, Location::Midpoint(a, b));
            }
            rel => {
                assert!(rel.starts_with(['-', '+']));
                let (x, y) = rel.split_once(',').unwrap();
                let (x, y) = (x.parse().unwrap(), y.parse().unwrap());
                words.next().unwrap(); // skip 'from'
                let b = words.next().unwrap().into();
                res.insert(name, Location::Relative(Point::new(x, y), b));
            }
        }
        assert!(words.next().is_none());
    }
    res
}

fn solve(name: Name, locations: &Input) -> Point {
    let mut locations = locations.clone();
    let mut stack = Vec::new();
    stack.push(name.clone());
    while let Some(name) = stack.pop() {
        match &locations[&name] {
            Location::Coord(_) => continue, // we're done here
            Location::Relative(point, other) => {
                match locations[other] {
                    Location::Coord(o) => {
                        locations.insert(name, Location::Coord(o.add(*point)));
                    }
                    _ => {
                        stack.push(name);
                        stack.push(other.clone()); // find other before us
                    }
                }
            }
            Location::Midpoint(a, b) => {
                let a = match locations[a] {
                    Location::Coord(p) => p,
                    _ => {
                        stack.push(name);
                        stack.push(a.clone()); // find other before us
                        continue;
                    }
                };
                let b = match locations[b] {
                    Location::Coord(p) => p,
                    _ => {
                        stack.push(name);
                        stack.push(b.clone()); // find other before us
                        continue;
                    }
                };
                locations.insert(name, Location::Coord(a.midpoint(b)));
            }
        }
    }
    let Location::Coord(p) = locations[&name] else { unreachable!() };
    p
}

#[aoc(day7, part1)]
fn part1(input: &Input) -> Point {
    solve("SHOVEL".into(), input)
}

/// Part 2 doesn't give all the information and you have to solve a system of equations for it.
// #[aoc(day7, part2)]
// fn part2(input: &Input) -> Point {
//     solve("X".into(), input)
// }

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
    #[test]
    fn part1() {
        assert_eq!(super::part1(&parse(INPUT)), Point::new(10185, 13797));
    }
    // No test for part 2
}
