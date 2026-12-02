use common::Solution;

const N: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

const DISTANCES: [[usize; N]; N] = build_distances();

const fn distance(a: Color, b: Color) -> usize {
    DISTANCES[a as usize][b as usize]
}

const fn build_distances() -> [[usize; N]; N] {
    let mut m = [[0; N]; N];
    let mut from_color = 0;
    while from_color < N {
        let mut to_color = 0;
        while to_color < N {
            // Same color means a full turn (N), so distances range from 1 to N
            m[from_color][to_color] = (to_color + N - from_color - 1) % N + 1;
            to_color += 1;
        }
        from_color += 1;
    }
    m
}

struct Day02;

fn total_distance(colors: &[Color]) -> u64 {
    let (_, total) = colors.iter().fold((Color::Red, 0), |(from, sum), &to| {
        (to, sum + distance(from, to))
    });
    total as u64
}

fn rearrange(input: &[Color]) -> Vec<Color> {
    let mut counts = [0usize; N];
    for &c in input {
        counts[c as usize] += 1;
    }

    [
        Color::Red,
        Color::Violet,
        Color::Blue,
        Color::Green,
        Color::Yellow,
        Color::Orange,
    ]
    .into_iter()
    .flat_map(|c| std::iter::repeat_n(c, counts[c as usize]))
    .collect()
}

impl Solution for Day02 {
    type Input = Vec<Color>;
    type Output1 = u64;
    type Output2 = u64;

    fn parse(input: &str) -> Self::Input {
        input.chars().map(Color::from_char).collect()
    }

    fn part1(input: &Self::Input) -> Self::Output1 {
        total_distance(input)
    }

    fn part2(input: &Self::Input) -> Self::Output2 {
        total_distance(&rearrange(input))
    }
}

common::main!(Day02);
