use common::Solution;
use std::{
    collections::HashMap,
    fmt,
    ops::{Add, Div, Sub},
};

#[derive(Clone, Copy, Debug)]
struct Point {
    x: f64,
    y: f64,
}

impl fmt::Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{}", self.x, self.y)
    }
}

impl Add for Point {
    type Output = Point;
    fn add(self, other: Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Point {
    type Output = Point;
    fn sub(self, other: Point) -> Point {
        Point {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

impl Div<f64> for Point {
    type Output = Point;
    fn div(self, k: f64) -> Point {
        Point {
            x: self.x / k,
            y: self.y / k,
        }
    }
}

impl Point {
    fn from_str(s: &str) -> Self {
        let (x, y) = s.split_once(',').unwrap();
        Point {
            x: x.trim().parse().unwrap(),
            y: y.trim().parse().unwrap(),
        }
    }
}

#[derive(Debug)]
enum Constraint {
    At(String, Point),
    Offset {
        name: String,
        from: String,
        offset_by: Point,
    },
    Between {
        name: String,
        a: String,
        b: String,
    },
}

struct Day07;

impl Day07 {
    fn solve(constraints: &[Constraint], target: &str) -> HashMap<String, Point> {
        let mut known: HashMap<String, Point> = HashMap::new();

        loop {
            let mut changed = false;

            for c in constraints {
                let derived: Vec<(&String, Point)> = match c {
                    Constraint::At(name, p) => vec![(name, *p)],
                    Constraint::Offset {
                        name,
                        from,
                        offset_by,
                    } => {
                        match (known.get(name), known.get(from)) {
                            (None, Some(&f)) => vec![(name, f + *offset_by)], // forward
                            (Some(&n), None) => vec![(from, n - *offset_by)], // backward
                            _ => vec![],
                        }
                    }
                    Constraint::Between { name, a, b } => {
                        match (known.get(name), known.get(a), known.get(b)) {
                            (None, Some(&pa), Some(&pb)) => vec![(name, (pa + pb) / 2.0)], // forward
                            (Some(&n), Some(&pa), None) => vec![(b, n + n - pa)], // backward
                            (Some(&n), None, Some(&pb)) => vec![(a, n + n - pb)], // backward
                            _ => vec![],
                        }
                    }
                };

                for (name, p) in derived {
                    if !known.contains_key(name) {
                        known.insert(name.clone(), p);
                        changed = true;
                    }
                }

                if known.contains_key(target) {
                    return known;
                }
            }

            if !changed {
                break;
            }
        }

        if let Some(p) = Self::eliminate(constraints, &known, target) {
            known.insert(target.to_string(), p);
        }

        known
    }

    fn eliminate(
        constraints: &[Constraint],
        known: &HashMap<String, Point>,
        target: &str,
    ) -> Option<Point> {
        let mut index: HashMap<&str, usize> = HashMap::new();
        let mut equations: Vec<Vec<(&str, f64)>> = Vec::new();
        let mut rhs: Vec<Point> = Vec::new();

        for c in constraints {
            let (terms, value): (Vec<(&str, f64)>, Point) = match c {
                Constraint::At(name, p) => (vec![(name, 1.0)], *p),
                Constraint::Offset {
                    name,
                    from,
                    offset_by,
                } => (vec![(name, 1.0), (from, -1.0)], *offset_by),
                Constraint::Between { name, a, b } => (
                    vec![(name, 2.0), (a, -1.0), (b, -1.0)],
                    Point { x: 0.0, y: 0.0 },
                ),
            };

            let mut value = value;
            let mut unknown_terms = Vec::new();
            for (n, coef) in terms {
                match known.get(n) {
                    Some(&p) => {
                        value.x -= coef * p.x;
                        value.y -= coef * p.y;
                    }
                    None => {
                        let next = index.len();
                        index.entry(n).or_insert(next);
                        unknown_terms.push((n, coef));
                    }
                }
            }
            if !unknown_terms.is_empty() {
                equations.push(unknown_terms);
                rhs.push(value);
            }
        }

        let target_col = *index.get(target)?;
        let n = index.len();

        let mut m: Vec<Vec<f64>> = equations
            .iter()
            .zip(&rhs)
            .map(|(terms, value)| {
                let mut row = vec![0.0; n + 2];
                for &(name, coef) in terms {
                    row[index[name]] += coef;
                }
                row[n] = value.x;
                row[n + 1] = value.y;
                row
            })
            .collect();

        const EPS: f64 = 1e-9;
        let mut pivot_row_of = vec![None; n];
        let mut r = 0;
        for col in 0..n {
            if r == m.len() {
                break;
            }
            let p = (r..m.len())
                .max_by(|&i, &j| m[i][col].abs().total_cmp(&m[j][col].abs()))
                .unwrap();
            if m[p][col].abs() < EPS {
                continue;
            }
            m.swap(r, p);
            let pv = m[r][col];
            m[r].iter_mut().for_each(|v| *v /= pv);
            for i in 0..m.len() {
                if i != r && m[i][col].abs() > EPS {
                    let f = m[i][col];
                    for j in col..n + 2 {
                        m[i][j] -= f * m[r][j];
                    }
                }
            }
            pivot_row_of[col] = Some(r);
            r += 1;
        }

        let row = &m[pivot_row_of[target_col]?];
        let depends_on_free = (0..n).any(|j| j != target_col && row[j].abs() > EPS);
        if depends_on_free {
            return None;
        }
        Some(Point {
            x: row[n],
            y: row[n + 1],
        })
    }
}

impl Solution for Day07 {
    type Input = Vec<Constraint>;
    type Output1 = Point;
    type Output2 = Point;

    fn parse(input: &str) -> Self::Input {
        input
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| {
                let w: Vec<&str> = line.split_whitespace().collect();
                match w.as_slice() {
                    [p, "is", "at", coord] => Constraint::At(p.to_string(), Point::from_str(coord)),
                    [p, "is", dist, "from", other] => Constraint::Offset {
                        name: p.to_string(),
                        from: other.to_string(),
                        offset_by: Point::from_str(dist),
                    },
                    [p, "is", "between", a, "and", b] => Constraint::Between {
                        name: p.to_string(),
                        a: a.to_string(),
                        b: b.to_string(),
                    },
                    _ => unreachable!("unexpected input: {line}"),
                }
            })
            .collect()
    }

    fn part1(input: &Self::Input) -> Self::Output1 {
        let target = "SHOVEL";
        Self::solve(input, target)
            .get(target)
            .copied()
            .unwrap_or_else(|| panic!("could not resolve {target}"))
    }

    fn part2(input: &Self::Input) -> Self::Output2 {
        let target = "X";
        Self::solve(input, target)
            .get(target)
            .copied()
            .unwrap_or_else(|| panic!("could not resolve {target}"))
    }
}

common::main!(Day07);
