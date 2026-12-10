use std::collections::HashSet;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Button {
    APPEND(u8),
    MULTIPLY(u8),
    DIVIDE(u8),
    REPLACE(u8, u8),
    OCTAL,
    BKSP,
}
impl Button {
    fn apply(self, num: u64) -> u64 {
        match self {
            Button::APPEND(b) => num * 10 + (b as u64),
            Button::MULTIPLY(b) => num * (b as u64),
            Button::DIVIDE(b) => num / (b as u64),
            Button::REPLACE(a, b) => num
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .expect("must be valid decimal"),
            Button::OCTAL => {
                format!("{num:o}").parse().expect("impossible, all octal is valid decimal")
            }
            Button::BKSP => num / 10, // remove rightmost value
        }
    }
}
impl FromStr for Button {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let chars = s.chars().collect::<Vec<_>>();
        assert!(chars.first() == Some(&'[') && chars.last() == Some(&']'));
        let chars = &chars[1..chars.len() - 1]; // skip []
        match chars[0] {
            '*' => Ok(Button::MULTIPLY(chars[1].to_digit(10).unwrap() as u8)),
            '/' => Ok(Button::DIVIDE(chars[1].to_digit(10).unwrap() as u8)),
            '0'..='9' => {
                let n1 = chars[0].to_digit(10).unwrap() as u8;
                if chars.len() == 1 {
                    Ok(Button::APPEND(n1))
                } else {
                    let n2 = chars[3].to_digit(10).unwrap() as u8;
                    Ok(Button::REPLACE(n1, n2))
                }
            }
            'o' => Ok(Button::OCTAL),
            'b' => Ok(Button::BKSP),
            _a => unreachable!("Read char: {_a}"),
        }
    }
}

type Input = Vec<Button>;
#[aoc_generator(day5)]
fn parse(input: &str) -> Input {
    input.split_whitespace().map(Button::from_str).map(Result::unwrap).collect()
}

#[aoc(day5, part1)]
fn part1(input: &Input) -> u64 {
    let mut seen = HashSet::new();
    let num = 0;
    for a in input {
        let num = a.apply(num);
        seen.insert(num);
        for b in input {
            let num = b.apply(num);
            seen.insert(num);
            for c in input {
                let num = c.apply(num);
                seen.insert(num);
            }
        }
    }
    // dbg!(input, &seen);
    seen.iter().sum()
}

fn p2_recur(val: u64, buttons: &[Button], seen: &mut HashSet<u64>) {
    let mut stack = Vec::new();
    stack.push((val, buttons.iter()));
    while let Some((val, mut iter)) = (stack.pop()) {
        let Some(b) = iter.next() else {
            continue;
        };
        stack.push((val, iter)); // put next iter on stack
        let val = b.apply(val);
        if val != 0 && val.ilog10() >= 4 {
            // note, since round down, only <log4 okay
            continue;
        }
        if seen.insert(val) {
            stack.push((val, buttons.iter())); // put new iteration on stack
        }
    }
}
#[aoc(day5, part2)]
fn part2(input: &Input) -> u64 {
    let mut seen = HashSet::new();
    p2_recur(0, input, &mut seen);
    seen.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    #[test]
    fn part1() {
        assert_eq!(super::part1(&parse(INPUT)), 4268);
    }
    #[test]
    fn part2() {
        assert_eq!(super::part2(&parse(INPUT)), 35332647);
    }
}
