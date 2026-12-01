use std::collections::HashMap;

use aoc::IterJunk;
use aoc::input_str;

fn part1(counts: &HashMap<u64, u64>) -> u64 {
    counts.iter().k_largest(3).map(|(k, _)| *k).product()
}

fn part2(counts: &HashMap<u64, u64>) -> u64 {
    counts.iter().k_smallest(3).map(|(k, _)| *k).product()
}

fn count(input: &str) -> HashMap<u64, u64> {
    let mut map = HashMap::new();
    for n in input.lines().map(|l| l.parse::<u64>().unwrap()) {
        *map.entry(n).or_insert(0) += 1;
    }
    map
}

pub fn main() {
    let input = input_str!(2026, 1);
    let counts = count(&input);

    let start = std::time::Instant::now();
    println!("Part 1: {}", part1(&counts));
    println!("Time: {:?}", start.elapsed());

    let start = std::time::Instant::now();
    println!("Part 2: {}", part2(&counts));
    println!("Time: {:?}", start.elapsed());
}
