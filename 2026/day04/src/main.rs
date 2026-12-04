use common::Solution;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn from_char(c: char) -> Self {
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("unknown color {c:?}"),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Slot {
    Known(Color),
    Wildcard,
}

impl Slot {
    fn from_char(c: char) -> Self {
        match c {
            '?' => Self::Wildcard,
            c => Slot::Known(Color::from_char(c)),
        }
    }
}

struct Day04;

fn min_instructions(barcode: &[Slot]) -> u64 {
    (1..=barcode.len())
        .find(|&pattern_len| pattern_fits(barcode, pattern_len))
        .unwrap_or(1) as u64
}

fn pattern_fits(barcode: &[Slot], pattern_len: usize) -> bool {
    let mut pattern: Vec<Option<Color>> = vec![None; pattern_len];

    for (position, slot) in barcode.iter().enumerate() {
        let Slot::Known(color) = slot else {
            continue;
        };
        let pattern_index = position % pattern_len;
        match pattern[pattern_index] {
            None => pattern[pattern_index] = Some(*color),
            Some(expected_color) if expected_color != *color => return false,
            Some(_) => {}
        }
    }
    true
}

impl Solution for Day04 {
    type Input = Vec<Vec<Slot>>;
    type Output1 = u64;
    type Output2 = u64;

    fn parse(input: &str) -> Self::Input {
        input
            .lines()
            .map(|line| line.chars().map(Slot::from_char).collect())
            .collect()
    }

    fn part1(input: &Self::Input) -> Self::Output1 {
        input.iter().map(|barcode| min_instructions(barcode)).sum()
    }

    fn part2(input: &Self::Input) -> Self::Output2 {
        let full_barcode: Vec<Slot> = input.concat();
        min_instructions(&full_barcode)
    }
}

common::main!(Day04);
