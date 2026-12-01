use std::collections::HashMap;

use common::Solution;

enum Order {
    MostFrequent,
    LeastFrequent,
}

/// Product of the `k` values that appear most or least often in `input`.
fn product_of_k(input: &[u64], k: usize, order: Order) -> u64 {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for &num in input {
        *counts.entry(num).or_insert(0) += 1;
    }

    let mut entries: Vec<(u64, usize)> = counts.into_iter().collect();
    match order {
        Order::MostFrequent => entries.sort_by_key(|&(_, count)| std::cmp::Reverse(count)),
        Order::LeastFrequent => entries.sort_by_key(|&(_, count)| count),
    }

    entries.iter().take(k).map(|&(value, _)| value).product()
}

struct Day01;

impl Solution for Day01 {
    type Input = Vec<u64>;
    type Output1 = u64;
    type Output2 = u64;

    fn parse(input: &str) -> Self::Input {
        input
            .lines()
            .filter_map(|line| line.trim().parse::<u64>().ok())
            .collect()
    }

    fn part1(input: &Self::Input) -> Self::Output1 {
        product_of_k(input, 3, Order::MostFrequent)
    }

    fn part2(input: &Self::Input) -> Self::Output2 {
        product_of_k(input, 3, Order::LeastFrequent)
    }
}

common::main!(Day01);
