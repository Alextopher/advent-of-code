use std::{cmp::Reverse, collections::HashSet};

use aoc::{bench, input_bytes};

struct Racetrack<'a> {
    grid: &'a [u8],
    width: usize,
    height: usize,
    start: (usize, usize),
    finish: (usize, usize),
}

impl<'a> Racetrack<'a> {
    fn new(grid: &'a [u8]) -> Self {
        let width = grid.iter().position(|&c| c == b'\n').unwrap_or(grid.len());
        // Rows are `width` bytes plus a newline; the last row may lack one.
        let stride = width + 1;
        let height = grid.len().div_ceil(stride);

        let mut start = (0, 0);
        let mut finish = (0, 0);
        for (i, &c) in grid.iter().enumerate() {
            match c {
                b'S' => start = (i % stride, i / stride),
                b'E' => finish = (i % stride, i / stride),
                _ => {}
            }
        }

        Self {
            grid,
            width,
            height,
            start,
            finish,
        }
    }

    /// Byte offset of `(x, y)` in the grid, accounting for the newline after each row.
    fn index(&self, (x, y): (usize, usize)) -> usize {
        y * (self.width + 1) + x
    }

    /// Get the byte at `(x, y)` in the grid.
    fn neighbors(&self, (x, y): (usize, usize)) -> [Option<(usize, usize, u8)>; 4] {
        let mut neighbors = [None; 4];
        if x > 0 {
            neighbors[0] = self.get_neighbor((x, y), (x - 1, y));
        }
        if x < self.width - 1 {
            neighbors[1] = self.get_neighbor((x, y), (x + 1, y));
        }
        if y > 0 {
            neighbors[2] = self.get_neighbor((x, y), (x, y - 1));
        }
        if y < self.height - 1 {
            neighbors[3] = self.get_neighbor((x, y), (x, y + 1));
        }
        neighbors
    }

    fn get_neighbor(
        &self,
        (x, y): (usize, usize),
        (nx, ny): (usize, usize),
    ) -> Option<(usize, usize, u8)> {
        if nx >= self.width || ny >= self.height {
            return None;
        }
        Some((nx, ny, self.grid[self.index((nx, ny))]))
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct State {
    position: (usize, usize),
    cheats: u8,
    cost: usize,
}

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.cost.cmp(&other.cost)
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn part1_neighbors(grid: &Racetrack, state: &State) -> [Option<State>; 4] {
    let can_cheat = state.cheats > 0;

    let mut neighbors = [None; 4];
    for (index, (nx, ny, cell)) in grid
        .neighbors(state.position)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if cell == b'#' && can_cheat {
            neighbors[index] = Some(State {
                position: (nx, ny),
                cheats: state.cheats - 1,
                cost: state.cost + 1,
            });
        } else if cell == b'.' {
            neighbors[index] = Some(State {
                position: (nx, ny),
                cheats: state.cheats,
                cost: state.cost + 1,
            });
        }
    }

    neighbors
}

fn part1(grid: &Racetrack) -> usize {
    let mut stack = Vec::new();
    let mut visited = HashSet::new();
    let mut wins = 0;

    stack.push(State {
        position: grid.start,
        cheats: 2,
        cost: 0,
    });

    while let Some(state) = stack.pop() {
        if visited.contains(&state) {
            continue;
        }

        if state.position == grid.finish {
            continue;
        }

        best.insert(state, state.cost);
        for neighbor in part1_neighbors(&grid, &state) {
            if let Some(neighbor) = neighbor {
                pq.push(Reverse(neighbor));
            }
        }
    }

    success
}

fn main() {
    let input = input_bytes!(2024, 20);

    let grid = bench("parse", || Racetrack::new(&input));
    let result = bench("part1", || part1(&grid));
    println!("{result}");
}

#[test]
fn test_part1() {
    let input = "###############\n#...#...#.....#\n#.#.#.#.#.###.#\n#S#...#.#.#...#\n#######.#.#.###\n#######.#.#...#\n#######.#.###.#\n###..E#...#...#\n###.#######.###\n#...###...#...#\n#.#####.#.###.#\n#.#...#.#.#...#\n#.#.#.#.#.#.###\n#...#...#...###\n###############";
    let grid = Racetrack::new(input.as_bytes());
    assert_eq!(part1(&grid), 10);
}
