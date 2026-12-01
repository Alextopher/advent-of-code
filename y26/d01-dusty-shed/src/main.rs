#![cfg_attr(test, feature(test))]

use aoc::IterJunk;
use aoc::input_str;
use rustc_hash::FxHashMap;

fn hashmap(input: &str) -> (u64, u64) {
    let mut counts = FxHashMap::default();
    for n in input.lines().map(|l| l.parse::<u64>().unwrap()) {
        *counts.entry(n).or_insert(0) += 1;
    }

    let part1 = counts
        .iter()
        .k_largest_by_key(3, |(_, c)| **c)
        .map(|(k, _)| *k)
        .product();

    let part2 = counts
        .iter()
        .k_smallest_by_key(3, |(_, c)| **c)
        .map(|(k, _)| *k)
        .product();

    (part1, part2)
}

// credit: https://github.com/michel-kraemer/adventofcode-rust/blob/main/2026/day01/src/main.rs
fn sort_only(input: &str) -> (u64, u64) {
    let mut lines = input
        .lines()
        .map(|l| l.parse::<u64>().unwrap())
        .collect::<Vec<_>>();

    // sort input
    lines.sort_unstable();

    // accumulate counts per number
    let mut counts: Vec<(u64, u64)> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let mut c = 1;
        while i < lines.len() - 1 && lines[i] == lines[i + 1] {
            c += 1;
            i += 1;
        }
        counts.push((lines[i], c));
        i += 1;
    }

    // sort by counts
    counts.sort_unstable_by_key(|c| c.1);

    // part 1
    let part1 = counts[counts.len() - 3..]
        .iter()
        .map(|c| c.0)
        .product::<u64>();

    // part 2
    let part2 = counts[0..3].iter().map(|c| c.0).product::<u64>();

    (part1, part2)
}

pub fn main() {
    let input = input_str!(2026, 1);

    let start = std::time::Instant::now();
    let (part1, part2) = hashmap(&input);
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
    println!("Time: {:?}", start.elapsed());

    let start = std::time::Instant::now();
    let (part1, part2) = sort_only(&input);
    println!("Part 1: {}", part1);
    println!("Part 2: {}", part2);
    println!("Time: {:?}", start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    extern crate test;
    use test::{Bencher, black_box};

    #[bench]
    fn bench_count(b: &mut Bencher) {
        let input = input_str!(2026, 1);
        b.iter(|| hashmap(black_box(&input)));
    }

    #[bench]
    fn bench_sort_only(b: &mut Bencher) {
        let input = input_str!(2026, 1);
        b.iter(|| sort_only(black_box(&input)));
    }
}
