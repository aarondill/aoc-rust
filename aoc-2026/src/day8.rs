use std::ops::Range;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
struct Input {
    seed: String,
    location: Range<usize>,
}
#[aoc_generator(day8)]
fn parse(input: &str) -> Input {
    let mut lines = input.lines();
    let seed = lines.next().unwrap().strip_prefix("Seed: ").unwrap().to_string();
    let start: usize =
        lines.next().unwrap().strip_prefix("Password start: ").unwrap().parse().unwrap();
    let len: usize =
        lines.next().unwrap().strip_prefix("Password length: ").unwrap().parse().unwrap();
    // start is 1 indexed
    let start = start - 1;
    Input { seed, location: start..start + len }
}

#[aoc(day8, part1)]
fn part1(input: &Input) -> String {
    let input = input.clone();
    let mut pass = input.seed;
    let mut i = 1;
    while pass.len() < input.location.end {
        let s = pass[i - 1..(i - 1) + i].to_string();
        for c in s.chars().rev() {
            pass.push(c);
        }
        i += 1;
    }
    pass[input.location].to_string()
}

// #[aoc(day8, part2)]
// fn part2(input: &Input) -> String {
//     let input = Input {
//         location: input.location.start + 100000000000000..input.location.end + 100000000000000,
//         ..input.clone()
//     };
//     // This obviously isn't gonna work
//     part1(&input)
// }

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";
    #[test]
    fn part1() {
        assert_eq!(super::part1(&parse(INPUT)), "dceacbed".to_string());
    }
    // #[test]
    // fn part2() {
    //     assert_eq!(super::part2(&parse(INPUT)), "edebcaac".to_string());
    // }
}
