use common::Solution;

#[derive(Debug, Clone, Copy)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    const ALL: [Direction; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    fn opposite(self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Right => Self::Left,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
        }
    }
}

// The board cannot be completed: a guess was wrong.
#[derive(Debug)]
struct Contradiction;

// Which deductions `propagate` is allowed to make.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Rules {
    // Part 1: edges, neighbours agree, two-and-two.
    Local,
    // Part 2: Local + all traces must form a single closed loop.
    SingleLoop,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Link {
    Unknown,
    Connected,
    Disconnected,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct Sides {
    up: Link,
    right: Link,
    down: Link,
    left: Link,
}

impl Sides {
    fn unknown() -> Self {
        Self {
            up: Link::Unknown,
            right: Link::Unknown,
            down: Link::Unknown,
            left: Link::Unknown,
        }
    }

    fn known(up: bool, right: bool, down: bool, left: bool) -> Self {
        let link = |connected: bool| {
            if connected {
                Link::Connected
            } else {
                Link::Disconnected
            }
        };
        Self {
            up: link(up),
            right: link(right),
            down: link(down),
            left: link(left),
        }
    }

    fn get(&self, dir: Direction) -> Link {
        match dir {
            Direction::Up => self.up,
            Direction::Right => self.right,
            Direction::Down => self.down,
            Direction::Left => self.left,
        }
    }

    fn set(&mut self, dir: Direction, link: Link) {
        match dir {
            Direction::Up => self.up = link,
            Direction::Right => self.right = link,
            Direction::Down => self.down = link,
            Direction::Left => self.left = link,
        }
    }

    fn count(&self, link: Link) -> usize {
        Direction::ALL
            .iter()
            .filter(|&&d| self.get(d) == link)
            .count()
    }

    // A trace has exactly two connections: once two sides are Connected the
    // others are Disconnected, and once two are Disconnected the others are Connected.
    // Fails if more than two sides are Connected or Disconnected.
    fn complete(&mut self) -> Result<(), Contradiction> {
        let connected = self.count(Link::Connected);
        let disconnected = self.count(Link::Disconnected);
        if connected > 2 || disconnected > 2 {
            return Err(Contradiction);
        }
        let fill = if connected == 2 {
            Link::Disconnected
        } else if disconnected == 2 {
            Link::Connected
        } else {
            return Ok(());
        };
        for dir in Direction::ALL {
            if self.get(dir) == Link::Unknown {
                self.set(dir, fill);
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy)]
enum Cell {
    Blocked,
    Open(Sides),
}

impl Cell {
    fn from_char(c: char) -> Self {
        match c {
            '#' => Self::Blocked,
            '.' => Self::Open(Sides::unknown()),
            '|' => Self::Open(Sides::known(true, false, true, false)),
            '-' => Self::Open(Sides::known(false, true, false, true)),
            'F' => Self::Open(Sides::known(false, true, true, false)),
            '7' => Self::Open(Sides::known(false, false, true, true)),
            'L' => Self::Open(Sides::known(true, true, false, false)),
            'J' => Self::Open(Sides::known(true, false, false, true)),
            other => panic!("invalid tile: {other:?}"),
        }
    }

    fn base_cost(&self) -> u64 {
        use Link::Connected as C;
        let Self::Open(sides) = self else {
            return 0;
        };
        match (&sides.up, &sides.right, &sides.down, &sides.left) {
            (C, _, C, _) => 2,  // |
            (_, C, _, C) => 3,  // -
            (_, C, C, _) => 5,  // F
            (_, _, C, C) => 7,  // 7
            (C, C, _, _) => 11, // L
            (C, _, _, C) => 13, // J
            _ => 0,
        }
    }
}

#[derive(Debug, Clone)]
struct Board {
    width: usize,
    height: usize,
    cells: Vec<Cell>, // cells[row * width + col]
}

impl Board {
    fn from_input(input: &str) -> Self {
        let height = input.lines().count();
        let width = input.lines().next().unwrap().len();
        let cells = input
            .lines()
            .flat_map(|line| line.chars().map(Cell::from_char))
            .collect();

        Board {
            width,
            height,
            cells,
        }
    }

    // Index of the neighbouring cell in the given direction, or None outside the board.
    fn neighbor_index(&self, i: usize, dir: Direction) -> Option<usize> {
        let (row, col) = (i / self.width, i % self.width);
        let (row, col) = match dir {
            Direction::Up => (row.checked_sub(1)?, col),
            Direction::Right => (row, col + 1),
            Direction::Down => (row + 1, col),
            Direction::Left => (row, col.checked_sub(1)?),
        };
        if row >= self.height || col >= self.width {
            return None;
        }
        Some(row * self.width + col)
    }

    fn sides(&self, i: usize) -> Option<&Sides> {
        match &self.cells[i] {
            Cell::Blocked => None,
            Cell::Open(sides) => Some(sides),
        }
    }

    fn sides_mut(&mut self, i: usize) -> Option<&mut Sides> {
        match &mut self.cells[i] {
            Cell::Blocked => None,
            Cell::Open(sides) => Some(sides),
        }
    }

    fn open_count(&self) -> usize {
        self.cells
            .iter()
            .filter(|c| matches!(c, Cell::Open(_)))
            .count()
    }

    // Part 1: fill in every damaged trace whose shape is forced by local rules.
    fn repaired(&self) -> Board {
        let mut board = self.clone();
        board
            .propagate(Rules::Local)
            .expect("input board is inconsistent");
        board
    }

    // Part 2: fill in every damaged trace so that all traces form a single closed loop.
    fn looped(&self) -> Board {
        Self::search(self.clone()).expect("no single loop exists")
    }

    // Deduce as much as possible, then guess an Unknown side and backtrack on contradiction.
    fn search(mut board: Board) -> Option<Board> {
        board.propagate(Rules::SingleLoop).ok()?;
        let Some((i, dir)) = board.pick_unknown() else {
            return Some(board); // fully known, and propagate found no early loop
        };
        for link in [Link::Connected, Link::Disconnected] {
            let mut guess = board.clone();
            guess.sides_mut(i).unwrap().set(dir, link);
            if let Some(solved) = Self::search(guess) {
                return Some(solved);
            }
        }
        None
    }

    // Unknown side to guess, preferring the end of a chain (fewest options left).
    fn pick_unknown(&self) -> Option<(usize, Direction)> {
        let unknown_side = |i: usize| {
            let sides = self.sides(i)?;
            Direction::ALL
                .into_iter()
                .find(|&d| sides.get(d) == Link::Unknown)
                .map(|d| (i, d))
        };
        let chain_end = (0..self.cells.len())
            .filter(|&i| self.sides(i).is_some_and(|s| s.count(Link::Connected) == 1))
            .find_map(unknown_side);
        chain_end.or_else(|| (0..self.cells.len()).find_map(unknown_side))
    }

    // Applies the rules until nothing changes.
    fn propagate(&mut self, rules: Rules) -> Result<(), Contradiction> {
        loop {
            let mut changed = self.propagate_local()?;
            if !changed && rules == Rules::SingleLoop {
                changed = self.propagate_loop()?;
            }
            if !changed {
                return Ok(());
            }
        }
    }

    // One pass of the local rules over every cell. Returns whether anything changed.
    fn propagate_local(&mut self) -> Result<bool, Contradiction> {
        let mut changed = false;
        for i in 0..self.cells.len() {
            let Some(&old) = self.sides(i) else {
                continue;
            };
            let mut sides = old;
            for dir in Direction::ALL {
                // Edges and obstructions never connect; otherwise both
                // tiles must agree on the side they share.
                let facing = match self.neighbor_index(i, dir).and_then(|n| self.sides(n)) {
                    None => Link::Disconnected,
                    Some(other) => other.get(dir.opposite()),
                };
                match (sides.get(dir), facing) {
                    (Link::Unknown, _) => sides.set(dir, facing),
                    (_, Link::Unknown) => {} // the neighbour will copy ours
                    (mine, theirs) if mine != theirs => return Err(Contradiction),
                    _ => {}
                }
            }
            sides.complete()?;
            if sides != old {
                *self.sides_mut(i).unwrap() = sides;
                changed = true;
            }
        }
        Ok(changed)
    }

    // Loop rule: follow every chain of Connected sides.
    // - Two ends of the same chain that touch through an Unknown side: joining them
    //   closes a loop, which is only allowed if the chain already holds every open tile.
    // - A closed loop that misses some open tile is a contradiction.
    // Returns whether anything changed.
    fn propagate_loop(&mut self) -> Result<bool, Contradiction> {
        let total = self.open_count();
        let mut visited = vec![false; self.cells.len()];
        let mut deductions = Vec::new();

        // Open chains, walked from one of their ends.
        for start in 0..self.cells.len() {
            if visited[start]
                || self.sides(start).map(|s| s.count(Link::Connected)) != Some(1)
            {
                continue;
            }
            let (end, len) = self.walk(start, &mut visited);
            let touching = Direction::ALL.into_iter().find(|&d| {
                self.neighbor_index(start, d) == Some(end)
                    && self.sides(start).unwrap().get(d) == Link::Unknown
            });
            if let Some(dir) = touching {
                let link = if len == total {
                    Link::Connected
                } else {
                    Link::Disconnected
                };
                deductions.push((start, dir, link));
            }
        }

        // Whatever is still unvisited with two Connected sides is on a closed loop.
        for start in 0..self.cells.len() {
            if !visited[start]
                && self.sides(start).map(|s| s.count(Link::Connected)) == Some(2)
            {
                let (_, len) = self.walk(start, &mut visited);
                if len != total {
                    return Err(Contradiction);
                }
            }
        }

        let changed = !deductions.is_empty();
        for (i, dir, link) in deductions {
            self.sides_mut(i).unwrap().set(dir, link);
        }
        Ok(changed)
    }

    // Follows Connected sides from `start` until a chain end or back to `start`.
    // Marks the cells as visited and returns the last cell and the number of cells.
    fn walk(&self, start: usize, visited: &mut [bool]) -> (usize, usize) {
        let (mut prev, mut cur, mut len) = (None, start, 1);
        visited[start] = true;
        loop {
            let sides = self.sides(cur).unwrap();
            let next = Direction::ALL
                .into_iter()
                .filter(|&d| sides.get(d) == Link::Connected)
                .filter_map(|d| self.neighbor_index(cur, d))
                .find(|&n| Some(n) != prev);
            match next {
                Some(n) if n != start => {
                    visited[n] = true;
                    (prev, cur, len) = (Some(cur), n, len + 1);
                }
                _ => return (cur, len),
            }
        }
    }

    // Total printing cost: base cost × (1 + row + 1000 × col) for every cell.
    fn cost(&self) -> u64 {
        self.cells
            .iter()
            .enumerate()
            .map(|(i, cell)| {
                let (row, col) = (i / self.width, i % self.width);
                cell.base_cost() * (1 + row as u64 + 1000 * col as u64)
            })
            .sum()
    }
}

struct Day09;

impl Solution for Day09 {
    type Input = Board;
    type Output1 = u64;
    type Output2 = u64;

    fn parse(input: &str) -> Self::Input {
        Board::from_input(input)
    }

    fn part1(input: &Self::Input) -> Self::Output1 {
        input.repaired().cost()
    }

    fn part2(input: &Self::Input) -> Self::Output2 {
        input.looped().cost()
    }
}

common::main!(Day09);
