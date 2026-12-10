use common::Solution;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, VecDeque};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Position {
    x: usize,
    y: usize,
}

#[derive(Debug, Clone, Copy)]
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

    fn step(self, p: Position) -> Option<Position> {
        match self {
            Direction::Up => Some(Position {
                x: p.x,
                y: p.y.checked_sub(1)?,
            }),
            Direction::Right => Some(Position { x: p.x + 1, y: p.y }),
            Direction::Down => Some(Position { x: p.x, y: p.y + 1 }),
            Direction::Left => Some(Position {
                x: p.x.checked_sub(1)?,
                y: p.y,
            }),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cell {
    Crystal,
    Path,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tile {
    Crystal,
    Path,
    Shelter,
    Robot,
}

impl Tile {
    fn from_char(c: char) -> Self {
        match c {
            '#' => Tile::Crystal,
            '.' => Tile::Path,
            'S' => Tile::Shelter,
            '@' => Tile::Robot,
            other => panic!("unexpected tile {other:?}"),
        }
    }
}

#[derive(Debug)]
struct Labyrinth {
    width: usize,
    height: usize,
    cells: Vec<Cell>,
    robot_starting_position: Position,
    shelter_position: Position,
}

impl Labyrinth {
    fn from_str(input: &str) -> Self {
        let rows: Vec<&str> = input.lines().collect();
        let height = rows.len();
        let width = rows[0].len();

        let mut cells = Vec::with_capacity(width * height);
        let mut robot_starting_position = None;
        let mut shelter_position = None;

        for (y, row) in rows.iter().enumerate() {
            for (x, c) in row.chars().enumerate() {
                let cell = match Tile::from_char(c) {
                    Tile::Crystal => Cell::Crystal,
                    Tile::Path => Cell::Path,
                    Tile::Robot => {
                        robot_starting_position = Some(Position { x, y });
                        Cell::Path
                    }
                    Tile::Shelter => {
                        shelter_position = Some(Position { x, y });
                        Cell::Path
                    }
                };
                cells.push(cell);
            }
        }

        Labyrinth {
            width,
            height,
            cells,
            robot_starting_position: robot_starting_position.expect("labyrinth has no robot"),
            shelter_position: shelter_position.expect("labyrinth has no shelter"),
        }
    }

    fn index(&self, p: Position) -> usize {
        p.y * self.width + p.x
    }

    fn get(&self, p: Position) -> Option<Cell> {
        (p.x < self.width && p.y < self.height).then(|| self.cells[self.index(p)])
    }

    fn move_robot(&self, i: usize, direction: Direction) -> usize {
        let position = Position {
            x: i % self.width,
            y: i / self.width,
        };
        match direction.step(position) {
            Some(next) if self.get(next) == Some(Cell::Path) => self.index(next),
            _ => i,
        }
    }

    fn distances_to_shelter(&self) -> Vec<Option<u64>> {
        let mut distances = vec![None; self.cells.len()];
        let mut queue = VecDeque::new();

        let shelter = self.index(self.shelter_position);
        distances[shelter] = Some(0);
        queue.push_back(shelter);

        while let Some(i) = queue.pop_front() {
            let steps = distances[i].expect("queued cells have a distance");
            for direction in Direction::ALL {
                let next = self.move_robot(i, direction);
                if distances[next].is_none() {
                    distances[next] = Some(steps + 1);
                    queue.push_back(next);
                }
            }
        }

        distances
    }

    fn shortest_path(&self) -> Option<u64> {
        self.distances_to_shelter()[self.index(self.robot_starting_position)]
    }
}

#[derive(Debug)]
struct Region {
    labyrinths: Vec<Labyrinth>,
}

impl Region {
    fn from_str(input: &str) -> Self {
        let rows: Vec<&str> = input.lines().collect();
        let width = rows[0].len();

        // Find the vertical walls
        let split_columns: Vec<usize> = (0..width)
            .filter(|&x| {
                rows.iter()
                    .all(|row| Tile::from_char(row.as_bytes()[x] as char) == Tile::Crystal)
            })
            .collect();

        // Recreate the individual labyrinths
        let labyrinths = split_columns
            .windows(2)
            .map(|w| {
                let sub_input = rows
                    .iter()
                    .map(|row| &row[w[0]..=w[1]])
                    .collect::<Vec<_>>()
                    .join("\n");
                Labyrinth::from_str(&sub_input)
            })
            .collect();

        Region { labyrinths }
    }

    fn a_star(&self) -> Option<u64> {
        let distances: Vec<Vec<Option<u64>>> = self
            .labyrinths
            .iter()
            .map(Labyrinth::distances_to_shelter)
            .collect();

        let heuristic = |state: &[usize]| -> Option<u64> {
            state
                .iter()
                .zip(&distances)
                .try_fold(0, |max, (&i, distances)| Some(max.max(distances[i]?)))
        };

        let start: Vec<usize> = self
            .labyrinths
            .iter()
            .map(|labyrinth| labyrinth.index(labyrinth.robot_starting_position))
            .collect();

        let mut best = HashMap::from([(start.clone(), 0)]);
        let mut heap = BinaryHeap::from([Reverse((heuristic(&start)?, 0, start))]);

        while let Some(Reverse((_, steps, state))) = heap.pop() {
            if best[&state] < steps {
                continue;
            }

            if heuristic(&state)? == 0 {
                return Some(steps);
            }

            for direction in Direction::ALL {
                let next: Vec<usize> = state
                    .iter()
                    .zip(&self.labyrinths)
                    .map(|(&i, labyrinth)| labyrinth.move_robot(i, direction))
                    .collect();
                let next_steps = steps + 1;
                if best.get(&next).is_none_or(|&known| next_steps < known) {
                    best.insert(next.clone(), next_steps);
                    heap.push(Reverse((next_steps + heuristic(&next)?, next_steps, next)));
                }
            }
        }

        None
    }
}

struct Day10;

impl Solution for Day10 {
    type Input = Vec<Region>;
    type Output1 = u64;
    type Output2 = u64;

    fn parse(input: &str) -> Self::Input {
        input
            .split("\n\n")
            .map(str::trim)
            .map(Region::from_str)
            .collect()
    }

    fn part1(input: &Self::Input) -> Self::Output1 {
        input
            .iter()
            .map(|region| {
                region
                    .labyrinths
                    .iter()
                    .map(|labyrinth| {
                        labyrinth
                            .shortest_path()
                            .expect("shelter is unreachable from the robot")
                    })
                    .sum::<u64>()
            })
            .product()
    }

    fn part2(input: &Self::Input) -> Self::Output2 {
        input
            .iter()
            .map(|region| {
                region
                    .a_star()
                    .expect("robots can never all be in their shelter")
            })
            .product()
    }
}

common::main!(Day10);
