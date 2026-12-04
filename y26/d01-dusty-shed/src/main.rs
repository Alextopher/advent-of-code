#![cfg_attr(test, feature(test))]

use aoc::IterJunk;
use aoc::{bench, input_str};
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

    let (p1, p2) = bench("Solve (hashmap)", || hashmap(input));
    println!("Part 1: {p1}");
    println!("Part 2: {p2}");

    // alternative implementation, which must agree with the above
    let sorted = bench("Solve (sort only)", || sort_only(input));
    assert_eq!((p1, p2), sorted);
}

#[cfg(test)]
extern crate test;

#[cfg(test)]
#[bench]
fn bench_count(b: &mut test::Bencher) {
    let input = input_str!(2026, 1);
    b.iter(|| hashmap(input));
}

#[cfg(test)]
#[bench]
fn bench_sort_only(b: &mut test::Bencher) {
    let input = input_str!(2026, 1);
    b.iter(|| sort_only(input));
}
