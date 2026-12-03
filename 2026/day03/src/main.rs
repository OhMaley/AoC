use common::Solution;

#[derive(Debug)]
enum Cell {
    Ground,
    Tree,
}

#[derive(Debug)]
pub struct Grid<T> {
    rows: usize,
    cols: usize,
    data: Vec<T>,
}

impl<T> Grid<T> {
    pub fn new(rows: usize, cols: usize, default_val: T) -> Self
    where
        T: Clone,
    {
        Self {
            rows,
            cols,
            data: vec![default_val; rows * cols],
        }
    }

    pub fn from_str<F, E>(input: &str, mut parse_cell: F) -> Result<Self, String>
    where
        F: FnMut(char) -> Result<T, E>,
        E: std::fmt::Display,
    {
        let mut rows = 0;
        let mut cols = None;
        let mut data = Vec::new();

        for (r, line) in input.lines().enumerate() {
            let mut row_len = 0;
            for (c, ch) in line.chars().enumerate() {
                let cell = parse_cell(ch).map_err(|e| format!("Error at ({}, {}): {}", r, c, e))?;
                data.push(cell);
                row_len += 1;
            }

            match cols {
                None => cols = Some(row_len),
                Some(expected) if expected != row_len => {
                    return Err(format!(
                        "Row {} has length {}, expected {}",
                        r, row_len, expected
                    ));
                }
                _ => {}
            }

            rows += 1;
        }

        Ok(Self {
            rows,
            cols: cols.unwrap_or(0),
            data,
        })
    }

    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        if row < self.rows && col < self.cols {
            Some(&self.data[row * self.cols + col])
        } else {
            None
        }
    }

    pub fn get_mut(&mut self, row: usize, col: usize) -> Option<&mut T> {
        if row < self.rows && col < self.cols {
            Some(&mut self.data[row * self.cols + col])
        } else {
            None
        }
    }
}

struct Day03;

impl Day03 {
    fn count_squares(input: &<Self as Solution>::Input, tilted: bool) -> u64 {
        let is_tree = |r: isize, c: isize| {
            r >= 0 && c >= 0 && matches!(input.get(r as usize, c as usize), Some(Cell::Tree))
        };

        let trees: Vec<(isize, isize)> = (0..input.rows)
            .flat_map(|r| (0..input.cols).map(move |c| (r, c)))
            .filter(|&(r, c)| matches!(input.get(r, c), Some(Cell::Tree)))
            .map(|(r, c)| (r as isize, c as isize))
            .collect();

        let mut count = 0;
        for &(pr, pc) in &trees {
            for &(qr, qc) in &trees {
                let (dr, dc) = (qr - pr, qc - pc);
                if dc <= 0 || dr < 0 || (!tilted && dr != 0) {
                    continue;
                }
                if is_tree(pr + dc, pc - dr) && is_tree(qr + dc, qc - dr) {
                    count += 1;
                }
            }
        }
        count
    }
}

impl Solution for Day03 {
    type Input = Grid<Cell>;
    type Output1 = u64;
    type Output2 = u64;

    fn parse(input: &str) -> Self::Input {
        let grid = Grid::from_str(input, |ch| match ch {
            '#' => Ok(Cell::Tree),
            '.' => Ok(Cell::Ground),
            other => Err(format!("unknown character '{}'", other)),
        })
        .unwrap();
        grid
    }

    fn part1(input: &Self::Input) -> Self::Output1 {
        Self::count_squares(input, false)
    }

    fn part2(input: &Self::Input) -> Self::Output2 {
        Self::count_squares(input, true)
    }
}

common::main!(Day03);
