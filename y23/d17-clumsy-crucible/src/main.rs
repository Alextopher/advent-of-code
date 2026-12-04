use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
};

use aoc::input_str;

struct Grid<'a> {
    input: &'a [u8],
    width: usize,
    height: usize,
}

impl<'a> Grid<'a> {
    fn new(input: &'a str) -> Self {
        let input = input.trim_end().as_bytes();
        let width = input
            .iter()
            .position(|&b| b == b'\n')
            .unwrap_or(input.len());
        // Each row is `width` digits plus a trailing '\n' (except the last row).
        let height = (input.len() + 1) / (width + 1);

        Self {
            input,
            width,
            height,
        }
    }

    fn get(&self, x: usize, y: usize) -> Option<u32> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some((self.input[y * (self.width + 1) + x] - b'0') as u32)
    }

    fn next_states(&self, state: &State) -> Vec<State> {
        // `horizontal` means the last move was horizontal, so we must now turn vertical.
        let (dx, dy): (isize, isize) = if state.horizontal { (0, 1) } else { (1, 0) };

        let mut states = Vec::new();
        for sign in [-1, 1] {
            let (mut x, mut y, mut cost) = (state.x, state.y, state.cost);
            for _ in 0..3 {
                let (Some(nx), Some(ny)) = (
                    x.checked_add_signed(dx * sign),
                    y.checked_add_signed(dy * sign),
                ) else {
                    break;
                };
                let Some(c) = self.get(nx, ny) else {
                    break;
                };
                (x, y, cost) = (nx, ny, cost + c);
                states.push(State {
                    cost,
                    x,
                    y,
                    horizontal: !state.horizontal,
                });
            }
        }

        states
    }

    fn next_states_2(&self, state: &State) -> Vec<State> {
        // `horizontal` means the last move was horizontal, so we must now turn vertical.
        let (dx, dy): (isize, isize) = if state.horizontal { (0, 1) } else { (1, 0) };

        let mut states = Vec::new();
        for sign in [-1, 1] {
            let (mut x, mut y, mut cost) = (state.x, state.y, state.cost);
            for d in 0..10 {
                let (Some(nx), Some(ny)) = (
                    x.checked_add_signed(dx * sign),
                    y.checked_add_signed(dy * sign),
                ) else {
                    break;
                };
                let Some(c) = self.get(nx, ny) else {
                    break;
                };
                (x, y, cost) = (nx, ny, cost + c);

                if d < 3 {
                    continue;
                }
                states.push(State {
                    cost,
                    x,
                    y,
                    horizontal: !state.horizontal,
                });
            }
        }

        states
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct State {
    cost: u32, // order key
    x: usize,
    y: usize,
    horizontal: bool,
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

fn part1(grid: &Grid) -> Option<u32> {
    let mut pq = BinaryHeap::new();
    let mut best: HashMap<(usize, usize, bool), u32> = HashMap::new();

    pq.push(Reverse(State {
        cost: 0,
        x: 0,
        y: 0,
        horizontal: false,
    }));
    pq.push(Reverse(State {
        cost: 0,
        x: 0,
        y: 0,
        horizontal: true,
    }));

    while let Some(Reverse(state)) = pq.pop() {
        if state.x == grid.width - 1 && state.y == grid.height - 1 {
            return Some(state.cost);
        }

        // if this is more expensive than the best we've seen, skip it
        if let Some(&best_cost) = best.get(&(state.x, state.y, state.horizontal)) {
            if best_cost <= state.cost {
                continue;
            }
        }

        best.insert((state.x, state.y, state.horizontal), state.cost);
        for next in grid.next_states(&state) {
            pq.push(Reverse(next));
        }
    }

    None
}

fn part2(grid: &Grid) -> Option<u32> {
    let mut pq = BinaryHeap::new();
    let mut best: HashMap<(usize, usize, bool), u32> = HashMap::new();

    pq.push(Reverse(State {
        cost: 0,
        x: 0,
        y: 0,
        horizontal: false,
    }));
    pq.push(Reverse(State {
        cost: 0,
        x: 0,
        y: 0,
        horizontal: true,
    }));

    while let Some(Reverse(state)) = pq.pop() {
        if state.x == grid.width - 1 && state.y == grid.height - 1 {
            return Some(state.cost);
        }

        // if this is more expensive than the best we've seen, skip it
        if let Some(&best_cost) = best.get(&(state.x, state.y, state.horizontal)) {
            if best_cost <= state.cost {
                continue;
            }
        }

        best.insert((state.x, state.y, state.horizontal), state.cost);
        for next in grid.next_states_2(&state) {
            pq.push(Reverse(next));
        }
    }

    None
}

fn main() {
    let input = input_str!(2023, 17);
    let grid = Grid::new(input);

    if let Some(cost) = part1(&grid) {
        println!("Part 1: {}", cost);
    } else {
        println!("Part 1: no solution");
    }

    if let Some(cost) = part2(&grid) {
        println!("Part 2: {}", cost);
    } else {
        println!("Part 2: no solution");
    }
}

#[test]
fn test_example1() {
    let example = Grid::new(
        "2413432311323\n3215453535623\n3255245654254\n3446585845452\n4546657867536\n1438598798454\n4457876987766\n3637877979653\n4654967986887\n4564679986453\n1224686865563\n2546548887735\n4322674655533",
    );
    assert_eq!(part1(&example), Some(102));
    assert_eq!(part2(&example), Some(94));
}

#[test]
fn test_example2() {
    let example2 =
        Grid::new("111111111111\n999999999991\n999999999991\n999999999991\n999999999991");
    assert_eq!(part2(&example2), Some(71));
}
