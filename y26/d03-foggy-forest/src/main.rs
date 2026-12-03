use std::collections::HashSet;

use aoc::input_str;
use itertools::Itertools;

fn part1(input: &str) -> usize {
    let rows: Vec<&[u8]> = input.lines().map(str::as_bytes).collect();
    let is_set = |x: usize, y: usize| rows.get(y).and_then(|r| r.get(x)) == Some(&b'#');

    // Axis-aligned squares have exactly one top edge: a pair (x1, x2) in the
    // same row.
    //
    // So we look at pairs of points within a row, then look for the bottom corners
    // `x2 - x1` rows below for membership.
    rows.iter()
        .enumerate()
        .map(|(y, row)| {
            let xs: Vec<usize> = row.iter().positions(|&c| c == b'#').collect();
            xs.iter()
                .array_combinations()
                .filter(|&[&x1, &x2]| {
                    let d = x2 - x1;
                    is_set(x1, y + d) && is_set(x2, y + d)
                })
                .count()
        })
        .sum()
}

fn part2(input: &str) -> usize {
    let grid: HashSet<(i64, i64)> = input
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
        .array_combinations()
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
