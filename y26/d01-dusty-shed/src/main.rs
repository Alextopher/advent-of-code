use std::{cmp::Reverse, collections::HashMap};

use aoc::input_str;

fn part1(input: &str) -> u64 {
    let mut map = HashMap::new();
    for n in input.lines().map(|l| l.parse::<u64>().unwrap()) {
        *map.entry(n).or_insert(0) += 1;
    }
    // get the 3 most common
    let mut counts: Vec<_> = map.into_iter().collect();
    counts.sort_by_key(|(_, count)| Reverse(*count));
    counts.iter().take(3).map(|(n, _)| n).product()
}

fn part2(input: &str) -> u64 {
    let mut map = HashMap::new();
    for n in input.lines().map(|l| l.parse::<u64>().unwrap()) {
        *map.entry(n).or_insert(0) += 1;
    }
    // get the 3 least common
    let mut counts: Vec<_> = map.into_iter().collect();
    counts.sort_by_key(|(_, count)| *count);
    counts.iter().take(3).map(|(n, _)| n).product()
}

pub fn main() {
    let input = input_str!(2026, 1);

    let start = std::time::Instant::now();
    println!("Part 1: {}", part1(&input));
    println!("Time: {:?}", start.elapsed());

    let start = std::time::Instant::now();
    println!("Part 2: {}", part2(&input));
    println!("Time: {:?}", start.elapsed());
}
