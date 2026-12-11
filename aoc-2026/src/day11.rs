#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Condition {
    Less(i64),
    Greater(i64),
}
impl Condition {
    fn eval(&self, acc: i64) -> bool {
        match self {
            Self::Less(v) => acc < *v,
            Self::Greater(v) => acc > *v,
        }
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Instruction {
    Increment(i64),
    NegAndIncr(i64),
}
impl Instruction {
    fn exec(&self, acc: i64, cond: &Option<Condition>) -> i64 {
        if cond.map_or(false, |c| !c.eval(acc)) {
            return acc;
        }
        match self {
            Instruction::Increment(b) => acc + b,
            Instruction::NegAndIncr(b) => b - acc,
        }
    }
}
type Input = Vec<(Instruction, Option<Condition>)>;
#[aoc_generator(day11)]
fn parse(input: &str) -> Input {
    input
        .lines()
        .map(|line| {
            let mut words = line.split_whitespace();
            assert_eq!(words.next(), Some("acc"));
            assert_eq!(words.next(), Some("="));
            let ins = match words.next().unwrap() {
                "acc" => {
                    assert_eq!(words.next(), Some("+"));
                    Instruction::Increment(words.next().unwrap().parse().expect("number format"))
                }
                num => {
                    assert_eq!(words.next(), Some("-"));
                    assert_eq!(words.next(), Some("acc"));
                    Instruction::NegAndIncr(num.parse().expect("number format"))
                }
            };
            let cond = words.next().map(|_if| {
                assert_eq!(_if, "if");
                assert_eq!(words.next(), Some("acc"));
                let sign = words.next().unwrap();
                let num = words.next().unwrap().parse().expect("number format");
                match sign {
                    ">" => Condition::Greater(num),
                    "<" => Condition::Less(num),
                    _ => unreachable!("invalid compare"),
                }
            });

            (ins, cond)
        })
        .collect()
}

#[aoc(day11, part1)]
fn part1(input: &Input) -> i64 {
    let mut acc = 2026;
    dbg!(input);
    for (ins, cond) in input {
        acc = ins.exec(acc, cond);
        dbg!(acc);
    }
    acc
}

// #[aoc(day11, part2)]
// fn part2(input: &Input) -> u64 {
//     todo!("part 2 is not implemented yet")
// }

#[cfg(test)]
mod tests {
    use super::*;
    const INPUT: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";
    #[test]
    fn part1() {
        assert_eq!(super::part1(&parse(INPUT)), 3545);
    }
    // #[test]
    // fn part2() {
    //     assert_eq!(super::part2(&parse(INPUT)), _);
    // }
}
