use std::str::FromStr;

use common::Solution;

#[derive(Debug, Clone, Copy)]
enum Operation {
    Add(i64),     // acc = acc + n
    SubFrom(i64), // acc = n - acc
}

#[derive(Debug, Clone, Copy)]
enum Condition {
    Lt(i64), // if acc < n
    Gt(i64), // if acc > n
}

/// Inclusive range of accumulator values: every `v` with `lo <= v <= hi`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Range {
    lo: i64,
    hi: i64,
}

#[derive(Debug, Clone, Copy)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

impl Condition {
    fn holds(self, acc: i64) -> bool {
        match self {
            Condition::Lt(n) => acc < n,
            Condition::Gt(n) => acc > n,
        }
    }
}

impl Condition {
    /// Splits `range` into (values where the condition holds, values where it does not).
    /// Either side is `None` when it is empty.
    fn split(self, range: Range) -> (Option<Range>, Option<Range>) {
        match self {
            // holds for v <= n - 1, fails for v >= n
            Condition::Lt(n) => (
                Range::new(range.lo, range.hi.min(n - 1)),
                Range::new(range.lo.max(n), range.hi),
            ),
            // holds for v >= n + 1, fails for v <= n
            Condition::Gt(n) => (
                Range::new(range.lo.max(n + 1), range.hi),
                Range::new(range.lo, range.hi.min(n)),
            ),
        }
    }
}

impl Operation {
    fn eval(self, acc: i64) -> i64 {
        match self {
            Operation::Add(n) => acc + n,
            Operation::SubFrom(n) => n - acc,
        }
    }

    /// Every value the operation can produce from `range` (forward).
    fn eval_range(self, range: Range) -> Range {
        match self {
            Operation::Add(n) => Range {
                lo: range.lo + n,
                hi: range.hi + n,
            },
            // n - v is decreasing in v, so the bounds swap
            Operation::SubFrom(n) => Range {
                lo: n - range.hi,
                hi: n - range.lo,
            },
        }
    }

    /// Every input that the operation maps into `range` (backward).
    fn invert_range(self, range: Range) -> Range {
        match self {
            Operation::Add(n) => Range {
                lo: range.lo - n,
                hi: range.hi - n,
            },
            // acc = n - v is its own inverse
            Operation::SubFrom(_) => self.eval_range(range),
        }
    }
}

impl Range {
    /// Returns `None` when `lo > hi` (empty range).
    fn new(lo: i64, hi: i64) -> Option<Range> {
        (lo <= hi).then_some(Range { lo, hi })
    }

    fn single(v: i64) -> Range {
        Range { lo: v, hi: v }
    }

    /// Number of integers in the range.
    fn len(self) -> u64 {
        (self.hi - self.lo) as u64 + 1
    }
}

impl Instruction {
    fn apply(&self, acc: i64) -> i64 {
        match self.condition {
            Some(c) if !c.holds(acc) => acc,
            _ => self.operation.eval(acc),
        }
    }

    /// Every input value that this instruction maps into `target`.
    /// The returned ranges are disjoint (at most two of them).
    fn invert_range(&self, target: Range) -> Vec<Range> {
        let before = self.operation.invert_range(target);
        match self.condition {
            None => vec![before],
            Some(c) => {
                // Inputs where the condition fails are left unchanged,
                // so they must already lie in `target`.
                let (_, unchanged) = c.split(target);
                // Inputs where the condition holds go through the operation.
                let (changed, _) = c.split(before);
                unchanged.into_iter().chain(changed).collect()
            }
        }
    }
}

/// Sorts ranges and merges those that overlap or touch, to keep the list short.
fn merge(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.sort_by_key(|r| r.lo);
    let mut merged: Vec<Range> = Vec::with_capacity(ranges.len());
    for r in ranges {
        match merged.last_mut() {
            Some(last) if r.lo <= last.hi + 1 => last.hi = last.hi.max(r.hi),
            _ => merged.push(r),
        }
    }
    merged
}

/// Every input value for which the whole program outputs `target`,
/// found by walking the instructions from last to first.
fn inputs_producing(program: &[Instruction], target: i64) -> Vec<Range> {
    program
        .iter()
        .rev()
        .fold(vec![Range::single(target)], |ranges, instr| {
            merge(ranges.into_iter().flat_map(|r| instr.invert_range(r)).collect())
        })
}

impl FromStr for Instruction {
    type Err = String;

    fn from_str(line: &str) -> Result<Self, Self::Err> {
        let rhs = line
            .strip_prefix("acc = ")
            .ok_or_else(|| format!("missing 'acc = ': {line}"))?;

        let (expr, cond) = match rhs.split_once(" if ") {
            Some((e, c)) => (e, Some(c)),
            None => (rhs, None),
        };

        let num = |s: &str| s.trim().parse::<i64>().map_err(|e| format!("{e}: {s:?}"));

        let operation = if let Some(n) = expr.strip_prefix("acc + ") {
            Operation::Add(num(n)?)
        } else if let Some(n) = expr.strip_suffix(" - acc") {
            Operation::SubFrom(num(n)?)
        } else {
            return Err(format!("unknown expression: {expr}"));
        };

        let condition = match cond {
            None => None,
            Some(c) => {
                let c = c
                    .strip_prefix("acc ")
                    .ok_or_else(|| format!("bad condition: {c}"))?;
                Some(if let Some(n) = c.strip_prefix("< ") {
                    Condition::Lt(num(n)?)
                } else if let Some(n) = c.strip_prefix("> ") {
                    Condition::Gt(num(n)?)
                } else {
                    return Err(format!("bad comparator: {c}"));
                })
            }
        };

        Ok(Instruction {
            operation,
            condition,
        })
    }
}

struct Day11;

impl Solution for Day11 {
    type Input = Vec<Instruction>;
    type Output1 = i64;
    type Output2 = u64;

    fn parse(input: &str) -> Self::Input {
        input
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(|l| l.parse().unwrap_or_else(|e| panic!("{e}")))
            .collect()
    }

    fn part1(input: &Self::Input) -> Self::Output1 {
        input.iter().fold(2026, |acc, instr| instr.apply(acc))
    }

    fn part2(input: &Self::Input) -> Self::Output2 {
        inputs_producing(input, 2026).iter().map(|r| r.len()).sum()
    }
}

common::main!(Day11);
