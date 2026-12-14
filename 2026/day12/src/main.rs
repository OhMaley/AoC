use common::Solution;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

/// Steps between doors, `[from][to]` indexed by `Direction as usize`; `None` when unreachable.
type DoorDistances = [[Option<usize>; 4]; 4];

#[derive(Clone, Copy)]
struct Position {
    x: usize,
    y: usize,
}

impl Position {
    fn step(self, direction: Direction, size: usize) -> Option<Position> {
        let Position { x, y } = self;
        match direction {
            Direction::Up => y.checked_sub(1).map(|y| Position { x, y }),
            Direction::Right => (x + 1 < size).then(|| Position { x: x + 1, y }),
            Direction::Down => (y + 1 < size).then(|| Position { x, y: y + 1 }),
            Direction::Left => x.checked_sub(1).map(|x| Position { x, y }),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Right,
        Direction::Down,
        Direction::Left,
    ];

    fn opposite(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Right => Direction::Left,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Tile {
    Wall,
    Path,
}

impl Tile {
    fn from_char(c: char) -> Self {
        match c {
            '#' => Tile::Wall,
            '.' => Tile::Path,
            other => panic!("unexpected tile {other:?}"),
        }
    }
}

#[derive(Debug)]
struct Grid<T> {
    size: usize,
    cells: Vec<T>,
    /// Filled by `init` on labyrinths; stays all `None` otherwise.
    door_distances: DoorDistances,
}

impl<T> Grid<T> {
    fn index(&self, p: Position) -> usize {
        p.y * self.size + p.x
    }
}

impl<T: Copy> Grid<T> {
    fn get(&self, p: Position) -> T {
        self.cells[self.index(p)]
    }
}

impl<T> Grid<T> {
    fn from_str(input: &str, to_cell: impl Fn(char) -> T) -> Self {
        let rows: Vec<&str> = input.lines().collect();
        let size = rows.len();

        let mut cells = Vec::with_capacity(size * size);
        for row in &rows {
            cells.extend(row.chars().map(&to_cell));
        }

        Grid {
            size,
            cells,
            door_distances: [[None; 4]; 4],
        }
    }
}

impl Grid<Tile> {
    /// Computes and stores the shortest distance between every pair of doors.
    fn init(&mut self) {
        let doors = self.doors();
        for (from, &start) in doors.iter().enumerate() {
            let distances = self.distances_from(start);
            for (to, &end) in doors.iter().enumerate() {
                self.door_distances[from][to] = distances[self.index(end)];
            }
        }
    }

    /// BFS from `start`: the number of steps to every cell, `None` where unreachable.
    fn distances_from(&self, start: Position) -> Vec<Option<usize>> {
        let mut distances = vec![None; self.cells.len()];
        distances[self.index(start)] = Some(0);
        let mut queue = VecDeque::from([(start, 0)]);

        while let Some((position, steps)) = queue.pop_front() {
            for direction in Direction::ALL {
                let Some(next) = position.step(direction, self.size) else {
                    continue;
                };
                let i = self.index(next);
                if matches!(self.cells[i], Tile::Path) && distances[i].is_none() {
                    distances[i] = Some(steps + 1);
                    queue.push_back((next, steps + 1));
                }
            }
        }

        distances
    }

    fn doors(&self) -> [Position; 4] {
        Direction::ALL.map(|side| self.door(side))
    }

    fn door(&self, side: Direction) -> Position {
        let last = self.size - 1;
        let mut openings = (0..self.size)
            .map(|i| match side {
                Direction::Up => Position { x: i, y: 0 },
                Direction::Right => Position { x: last, y: i },
                Direction::Down => Position { x: i, y: last },
                Direction::Left => Position { x: 0, y: i },
            })
            .filter(|&p| matches!(self.get(p), Tile::Path));

        let door = openings.next().expect("no opening on this edge");
        assert!(
            openings.next().is_none(),
            "more than one opening on this edge"
        );
        door
    }
}

impl Grid<char> {
    fn block_distances(&self, blocks: &HashMap<char, DoorDistances>) -> DoorDistances {
        let middle = self.size / 2;
        let last = self.size - 1;
        let door_cells = [
            Position { x: middle, y: 0 },
            Position { x: last, y: middle },
            Position { x: middle, y: last },
            Position { x: 0, y: middle },
        ];

        let mut result = [[None; 4]; 4];
        for from in Direction::ALL {
            let distances = self.shortest_paths(blocks, &[(door_cells[from as usize], from)]);
            for to in Direction::ALL {
                result[from as usize][to as usize] =
                    distances[self.node(door_cells[to as usize], to)];
            }
        }
        result
    }

    /// Dijkstra over (cell, door) nodes, starting at distance 0 from every source.
    /// Inside a cell, moving between doors costs that cell's block distance;
    /// stepping through a door into the neighbouring cell costs 1.
    fn shortest_paths(
        &self,
        blocks: &HashMap<char, DoorDistances>,
        sources: &[(Position, Direction)],
    ) -> Vec<Option<usize>> {
        let mut distances = vec![None; self.cells.len() * 4];
        let mut heap = BinaryHeap::new();
        for &(position, door) in sources {
            let node = self.node(position, door);
            distances[node] = Some(0);
            heap.push(Reverse((0, node)));
        }

        while let Some(Reverse((steps, node))) = heap.pop() {
            if distances[node] < Some(steps) {
                continue; // stale entry
            }
            let position = Position {
                x: node / 4 % self.size,
                y: node / 4 / self.size,
            };
            let door = Direction::ALL[node % 4];

            let inside = Direction::ALL.into_iter().filter_map(|to| {
                let cost = blocks[&self.get(position)][door as usize][to as usize]?;
                Some((self.node(position, to), cost))
            });
            let through = position
                .step(door, self.size)
                .map(|next| (self.node(next, door.opposite()), 1));

            for (next, cost) in inside.chain(through) {
                let candidate = steps + cost;
                if distances[next].is_none_or(|known| candidate < known) {
                    distances[next] = Some(candidate);
                    heap.push(Reverse((candidate, next)));
                }
            }
        }

        distances
    }

    fn node(&self, position: Position, door: Direction) -> usize {
        self.index(position) * 4 + door as usize
    }
}

#[derive(Debug)]
struct Room {
    name: char,
    labyrinth: Grid<Tile>,
    template: Grid<char>,
}

impl Room {
    fn from_str(block: &str) -> Self {
        let mut parts = block.split("\n\n").map(str::trim).filter(|p| !p.is_empty());
        let header = parts.next().expect("missing room header");
        let template = parts.next().expect("missing template grid");
        let labyrinth = parts.next().expect("missing labyrinth grid");

        let name = header.chars().nth(1).expect("missing room name");

        let mut labyrinth = Grid::from_str(labyrinth, Tile::from_char);
        labyrinth.init();

        Room {
            name,
            labyrinth,
            template: Grid::from_str(template, |c| c),
        }
    }
}
struct Day12;

impl Day12 {
    /// Fewest steps from the left edge to the right edge of room T's template
    /// after `expansions` recursive expansions.
    fn shortest_crossing(rooms: &HashMap<char, Room>, expansions: usize) -> Option<usize> {
        // Door distances of a single mundane room, then of ever larger expanded blocks.
        let mut blocks: HashMap<char, DoorDistances> = rooms
            .iter()
            .map(|(&name, room)| (name, room.labyrinth.door_distances))
            .collect();
        for _ in 0..expansions {
            blocks = rooms
                .iter()
                .map(|(&name, room)| (name, room.template.block_distances(&blocks)))
                .collect();
        }

        let map = &rooms[&'T'].template;
        let last = map.size - 1;
        let entries: Vec<_> = (0..map.size)
            .map(|y| (Position { x: 0, y }, Direction::Left))
            .collect();
        let distances = map.shortest_paths(&blocks, &entries);
        (0..map.size)
            .filter_map(|y| distances[map.node(Position { x: last, y }, Direction::Right)])
            .min()
    }
}

impl Solution for Day12 {
    type Input = HashMap<char, Room>;
    type Output1 = u64;
    type Output2 = u64;

    fn parse(input: &str) -> Self::Input {
        input
            .split("Room ")
            .filter(|block| !block.trim().is_empty())
            .map(|block| {
                let room = Room::from_str(block);
                (room.name, room)
            })
            .collect()
    }

    fn part1(input: &Self::Input) -> Self::Output1 {
        Self::shortest_crossing(input, 8).expect("no path across the workshop") as u64
    }

    fn part2(input: &Self::Input) -> Self::Output2 {
        0
    }
}

common::main!(Day12, "input.txt");
