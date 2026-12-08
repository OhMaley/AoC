use common::Solution;

#[derive(Debug)]
struct AlgoParams {
    seed: String,
    start_index: usize,
    length: usize,
}

struct Day08;

impl Day08 {
    // Returns the char at the given index of the extended seed string
    fn password_char(seed: &str, mut index: usize) -> char {
        let s = seed.len();
        while index >= s {
            // Distance past the end of the seed.
            let t = index - s;
            // Step that wrote this index: smallest n with n(n+1)/2 > t.
            let n = ((8 * t + 1).isqrt() - 1) / 2 + 1;
            // Offset inside step n's block.
            let k = t - (n - 1) * n / 2;
            // Block is a reversed copy of indices n-1..=2n-2.
            index = 2 * n - 2 - k;
        }
        seed.as_bytes()[index] as char
    }
}

impl Solution for Day08 {
    type Input = AlgoParams;
    type Output1 = String;
    type Output2 = String;

    fn parse(input: &str) -> Self::Input {
        let mut seed = None;
        let mut start_index = None;
        let mut length = None;

        for line in input.lines().map(str::trim).filter(|l| !l.is_empty()) {
            let (key, value) = line
                .split_once(':')
                .unwrap_or_else(|| panic!("invalid line: {line}"));
            let value = value.trim();
            match key.trim() {
                "Seed" => seed = Some(value.to_string()),
                "Password start" => start_index = Some(value.parse().expect("invalid start")),
                "Password length" => length = Some(value.parse().expect("invalid length")),
                other => panic!("unknown key: {other}"),
            }
        }

        AlgoParams {
            seed: seed.expect("missing Seed"),
            start_index: start_index.expect("missing Password start"),
            length: length.expect("missing Password length"),
        }
    }

    fn part1(input: &Self::Input) -> Self::Output1 {
        (input.start_index - 1..input.start_index - 1 + input.length)
            .map(|index| Self::password_char(&input.seed, index))
            .collect()
    }

    fn part2(input: &Self::Input) -> Self::Output2 {
        let offset: usize = 100000000000000;
        (input.start_index - 1 + offset..input.start_index - 1 + offset + input.length)
            .map(|index| Self::password_char(&input.seed, index))
            .collect()
    }
}

common::main!(Day08);
