use std::fmt::Display;

pub trait Solution {
    type Input;
    type Output1: Display;
    type Output2: Display;

    fn parse(input: &str) -> Self::Input;
    fn part1(input: &Self::Input) -> Self::Output1;
    fn part2(input: &Self::Input) -> Self::Output2;
}

/// Parses the raw input and prints both parts solution.
pub fn run<S: Solution>(raw: &str) {
    let input = S::parse(raw.trim());
    println!("Solution for part 1: {}", S::part1(&input));
    println!("Solution for part 2: {}", S::part2(&input));
}

/// Generates `main` for a day.
///
/// The input file is resolved relative to the day's crate directory and
/// defaults to `input.txt`; pass a second argument to override it:
/// `common::main!(Day01, "example.txt");`
#[macro_export]
macro_rules! main {
    ($solution:ty) => {
        $crate::main!($solution, "input.txt");
    };
    ($solution:ty, $file:expr) => {
        fn main() {
            let path = ::std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join($file);
            let raw = ::std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("Could not read {}: {e}", path.display()));
            $crate::run::<$solution>(&raw);
        }
    };
}
