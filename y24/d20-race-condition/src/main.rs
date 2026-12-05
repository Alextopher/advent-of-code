use std::collections::HashMap;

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

    /// Returns the byte at `(x, y)` in the grid.
    fn get(&self, (x, y): (usize, usize)) -> Option<u8> {
        if x >= self.width || y >= self.height {
            return None;
        }
        Some(self.grid[self.index((x, y))])
    }
}

fn part1<F: Fn(usize) -> bool>(grid: &Racetrack, p: F) -> usize {
    let mut path = vec![grid.start];
    let mut prev: Option<(usize, usize)> = None;
    let mut current = grid.start;

    while current != grid.finish {
        let next = [(0, 1), (1, 0), (0, -1), (-1, 0)]
            .into_iter()
            .find_map(|(dx, dy)| {
                let n = (
                    current.0.strict_add_signed(dx),
                    current.1.strict_add_signed(dy),
                );

                (Some(n) != prev && grid.get(n).is_some_and(|c| c != b'#')).then_some(n)
            })
            .expect("should only be a single path");

        prev = Some(current);
        current = next;
        path.push(current);
    }

    let distances: HashMap<(usize, usize), usize> = path
        .iter()
        .enumerate()
        .map(|(i, cell)| (*cell, i))
        .collect();

    let mut good_cuts = 0;
    for (dist, (x, y)) in path.iter().enumerate() {
        let skips = [(0, 2), (0, -2), (-2, 0), (2, 0)];
        for (dx, dy) in skips {
            // check if x + dx and y + dy are within bounds (without panic on underflow)
            if x.checked_add_signed(dx).is_some() && y.checked_add_signed(dy).is_some() {
                let skip = (
                    x.checked_add_signed(dx).unwrap(),
                    y.checked_add_signed(dy).unwrap(),
                );

                let Some(&skip_dist) = distances.get(&skip) else {
                    continue;
                };

                if p(skip_dist.saturating_sub(dist).saturating_sub(2)) {
                    good_cuts += 1;
                }
            }
        }
    }

    good_cuts
}

fn part2<F: Fn(usize) -> bool>(grid: &Racetrack, p: F) -> usize {
    let mut path = vec![grid.start];
    let mut prev: Option<(usize, usize)> = None;
    let mut current = grid.start;

    while current != grid.finish {
        let next = [(0, 1), (1, 0), (0, -1), (-1, 0)]
            .into_iter()
            .find_map(|(dx, dy)| {
                let n = (
                    current.0.strict_add_signed(dx),
                    current.1.strict_add_signed(dy),
                );

                (Some(n) != prev && grid.get(n).is_some_and(|c| c != b'#')).then_some(n)
            })
            .expect("should only be a single path");

        prev = Some(current);
        current = next;
        path.push(current);
    }

    let distances: HashMap<(usize, usize), usize> = path
        .iter()
        .enumerate()
        .map(|(i, cell)| (*cell, i))
        .collect();

    let mut good_cuts = 0;
    for (dist, (x, y)) in path.iter().enumerate() {
        for dy in -20isize..=20 {
            let rem = 20 - dy.abs();
            for dx in -rem..=rem {
                let (Some(x), Some(y)) = (x.checked_add_signed(dx), y.checked_add_signed(dy))
                else {
                    continue;
                };

                let Some(&skip_dist) = distances.get(&(x, y)) else {
                    continue;
                };

                // calculate the distance to the skip point
                let normal_dist = dy.abs() + dx.abs();
                if p(skip_dist
                    .saturating_sub(dist)
                    .saturating_sub_signed(normal_dist))
                {
                    good_cuts += 1;
                }
            }
        }
    }

    good_cuts
}

fn main() {
    let input = input_bytes!(2024, 20);

    let grid = bench("parse", || Racetrack::new(&input));
    let part1 = bench("part1", || part1(&grid, |d| d >= 100));
    println!("Part 1: {}", part1);

    let part2 = bench("part2", || part2(&grid, |d| d >= 100));
    println!("Part 2: {}", part2);
}

#[test]
fn test_part1() {
    let input = "###############\n#...#...#.....#\n#.#.#.#.#.###.#\n#S#...#.#.#...#\n#######.#.#.###\n#######.#.#...#\n#######.#.###.#\n###..E#...#...#\n###.#######.###\n#...###...#...#\n#.#####.#.###.#\n#.#...#.#.#...#\n#.#.#.#.#.#.###\n#...#...#...###\n###############";
    let grid = Racetrack::new(input.as_bytes());

    let results = [
        (14, 2),
        (14, 4),
        (2, 6),
        (4, 8),
        (2, 10),
        (3, 12),
        (1, 20),
        (1, 36),
        (1, 38),
        (1, 40),
        (1, 64),
    ];
    for (expected, actual) in results {
        assert_eq!(part1(&grid, |d| d == actual), expected);
    }

    // check all cheats values and produce a table
    for d in 1..=300 {
        let result = part1(&grid, |x| x == d);
        if result == 0 {
            continue;
        }
        println!("d={d} -> {result}");
    }

    // check how many cheats save at least 20 picoseconds
    let result = part1(&grid, |x| x >= 20);
    println!("cheats that save at least 20 picoseconds: {result}");
}

#[test]
fn test_part2() {
    let input = "###############\n#...#...#.....#\n#.#.#.#.#.###.#\n#S#...#.#.#...#\n#######.#.#.###\n#######.#.#...#\n#######.#.###.#\n###..E#...#...#\n###.#######.###\n#...###...#...#\n#.#####.#.###.#\n#.#...#.#.#...#\n#.#.#.#.#.#.###\n#...#...#...###\n###############";
    let grid = Racetrack::new(input.as_bytes());

    let results = [
        (32, 50),
        (31, 52),
        (29, 54),
        (39, 56),
        (25, 58),
        (23, 60),
        (20, 62),
        (19, 64),
        (12, 66),
        (14, 68),
        (12, 70),
        (22, 72),
        (4, 74),
        (3, 76),
    ];
    for (count, distance) in results {
        assert_eq!(part2(&grid, |x| x == distance), count, "d={distance}");
    }
}
