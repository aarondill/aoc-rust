#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Color {
    RED,
    ORANGE,
    YELLOW,
    GREEN,
    BLUE,
    VIOLET,
}
impl TryFrom<char> for Color {
    type Error = ();

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Self::RED),
            'o' => Ok(Self::ORANGE),
            'y' => Ok(Self::YELLOW),
            'g' => Ok(Self::GREEN),
            'b' => Ok(Self::BLUE),
            'v' => Ok(Self::VIOLET),
            '?' => Err(()),
            _ => panic!("invalid character: {c}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
struct BarCode {
    colors: Vec<Option<Color>>,
}
type Input = Vec<BarCode>;
#[aoc_generator(day4, part1)]
fn parse(input: &str) -> Input {
    input
        .lines() //
        .map(|l| BarCode { colors: l.chars().map(Color::try_from).map(Result::ok).collect() })
        .collect()
}
type Input2 = BarCode;
#[aoc_generator(day4, part2)]
fn parse2(input: &str) -> Input2 {
    BarCode {
        colors: input
            .chars()
            .filter(|c| !c.is_ascii_whitespace())
            .map(Color::try_from)
            .map(Result::ok)
            .collect(),
    }
}

fn get_instructions(code: &BarCode) -> Vec<Color> {
    let colors = &code.colors;
    'outer: for len in 1..=colors.len() {
        let mut ans: Vec<Option<Color>> = vec![None; len];
        for (i, e) in colors.iter().enumerate() {
            let Some(c) = e else {
                continue;
            };
            let old = ans[i % len].replace(c.clone());
            if let Some(o) = old
                && &o != c
            {
                // We can't print with a pattern of this len
                continue 'outer;
            }
        }
        return ans.iter().map(|o| o.unwrap_or(Color::RED)).collect();
    }
    unreachable!("Failed to get instructions"); // at worst, n instructions will always be possible.
}

#[aoc(day4, part1)]
fn part1(input: &Input) -> usize {
    input.iter().map(get_instructions).map(|v| v.len()).sum()
}

#[aoc(day4, part2)]
fn part2(input: &Input2) -> usize {
    get_instructions(input).len()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn part1() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        assert_eq!(super::part1(&parse(input)), 16);
    }
    #[test]
    fn part2() {
        let input = "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r";
        assert_eq!(super::part2(&parse2(input)), 16);
    }
}
