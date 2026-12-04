use aoc::input_str;
use itertools::Itertools;
use rustc_hash::FxHashSet;

fn part1(input: &str) -> usize {
    let mut n = 0;
    let mut grid: FxHashSet<(usize, usize)> = FxHashSet::default();
    for (y, line) in input.lines().enumerate() {
        n = y + 1;
        grid.extend(line.bytes().positions(|c| c == b'#').map(|x| (x, y)));
    }

    // Every axis-aligned square has exactly one top-left corner, so for each `#`
    // try every side length `d` and check the other three corners.
    grid.iter()
        .map(|&(x, y)| {
            (1..n - x.max(y))
                .filter(|&d| {
                    grid.contains(&(x + d, y))
                        && grid.contains(&(x, y + d))
                        && grid.contains(&(x + d, y + d))
                })
                .count()
        })
        .sum()
}

fn part2(input: &str) -> usize {
    let grid: FxHashSet<(i64, i64)> = input
        .lines()
        .enumerate()
        .flat_map(|(y, line)| {
            line.chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(move |(x, _)| (x as i64, y as i64))
        })
        .collect();

    let mut vertexes: Vec<(i64, i64)> = grid.iter().copied().collect();
    vertexes.sort_unstable_by_key(|(x, y)| (*x, *y));

    // Treat each pair as an edge (dx, dy); rotating it gives (-dy, dx), so the
    // other two corners are p2 + rot and p1 + rot.
    //
    // I need to filter each square edge vectors such that dx > 0 && dy >= 0
    // to avoid double-counting
    vertexes
        .iter()
        .array_combinations::<2>()
        .filter(|&[&(x1, y1), &(x2, y2)]| {
            let (dx, dy) = (x2 - x1, y2 - y1);
            (dx > 0 && dy >= 0)
                && grid.contains(&(x2 - dy, y2 + dx))
                && grid.contains(&(x1 - dy, y1 + dx))
        })
        .count()
}

use std::hint::black_box;
use std::time::Instant;

fn time<T>(label: &str, f: impl Fn() -> T) -> T {
    const N: u32 = 100;
    let result = f(); // warm-up, and gives us the answer
    let start = Instant::now();
    for _ in 0..N {
        black_box(f());
    }
    println!("{label}: {:?}/iter", start.elapsed() / N);
    result
}

fn main() {
    let input = input_str!(2026, 3);

    let p1 = time("Part 1", || part1(black_box(&input)));
    println!("Part 1: {p1}");

    let p2 = time("Part 2", || part2(black_box(&input)));
    println!("Part 2: {p2}");
}
