use common::Solution;
use itertools::Itertools;
use std::collections::BTreeSet;

#[derive(Debug)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

impl Button {
    fn parse(input: &str) -> Button {
        let inner = input
            .trim()
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .unwrap_or_else(|| panic!("unexpected input: {input:?}"));

        match inner {
            "oct" => Button::Octal,
            "bksp" => Button::Backspace,
            s if s.starts_with('*') => Button::Multiply(parse_num(&s[1..], input)),
            s if s.starts_with('/') => Button::Divide(parse_num(&s[1..], input)),
            s if s.contains("->") => {
                let (a, b) = s.split_once("->").unwrap();
                Button::Replace(parse_num(a, input), parse_num(b, input))
            }
            s => Button::Append(parse_num(s, input)),
        }
    }

    fn apply(&self, value: u64) -> u64 {
        let result = match self {
            Button::Append(a) => {
                if value == 0 {
                    *a
                } else {
                    format!("{value}{a}")
                        .parse()
                        .expect("append overflowed u64")
                }
            }
            Button::Multiply(a) => value.checked_mul(*a).expect("multiply overflowed u64"),
            Button::Divide(a) => value / a,
            Button::Replace(a, b) => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse()
                .expect("replace overflowed u64"),
            Button::Octal => format!("{value:o}").parse().expect("octal overflowed u64"),
            Button::Backspace => value / 10,
        };

        if result > 9999 { value } else { result }
    }
}

fn parse_num(s: &str, input: &str) -> u64 {
    s.parse()
        .unwrap_or_else(|_| panic!("unexpected input: {input:?}"))
}

struct Day05;

impl Solution for Day05 {
    type Input = Vec<Button>;
    type Output1 = u64;
    type Output2 = u64;

    fn parse(input: &str) -> Self::Input {
        input.split_whitespace().map(Button::parse).collect()
    }

    fn part1(input: &Self::Input) -> Self::Output1 {
        let combinations: Vec<Vec<&Button>> = (1..=3)
            .flat_map(|k| std::iter::repeat_n(input.iter(), k).multi_cartesian_product())
            .collect();

        let reachable: Vec<u64> = combinations
            .iter()
            .map(|seq| seq.iter().fold(0u64, |value, button| button.apply(value)))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();

        println!("{:?}", reachable);

        reachable.iter().sum()
    }

    fn part2(input: &Self::Input) -> Self::Output2 {
        let mut visited = vec![false; 10_000];
        let mut stack = vec![0u64];
        visited[0] = true;

        while let Some(value) = stack.pop() {
            for button in input {
                let next = button.apply(value) as usize;
                if !visited[next] {
                    visited[next] = true;
                    stack.push(next as u64);
                }
            }
        }

        visited
            .iter()
            .enumerate()
            .filter(|&(_, &seen)| seen)
            .map(|(value, _)| value as u64)
            .sum()
    }
}

common::main!(Day05);
