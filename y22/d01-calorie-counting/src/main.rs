use aoc::{bench, get_lines, iterstuff::IterJunk};
use itertools::Itertools;

/// Total calories carried by each elf.
fn parse(content: &str) -> Vec<i32> {
    get_lines(content)
        .group_by(String::is_empty)
        .into_iter()
        .filter_map(|(k, v)| (!k).then_some(v))
        .map(|g| g.into_iter().map(|c| c.parse::<i32>().unwrap()).sum())
        .collect_vec()
}

fn part1(elves: &[i32]) -> i32 {
    *elves.iter().max().unwrap()
}

fn part2(elves: &[i32]) -> i32 {
    elves.iter().copied().k_largest(3).sum()
}

fn main() {
    let input = aoc::input_str!(2022, 1);
    let elves = bench("Parse", || parse(input));
    let p1 = bench("Part 1", || part1(&elves));
    println!("Part 1: {p1}");
    let p2 = bench("Part 2", || part2(&elves));
    println!("Part 2: {p2}");
}

#[test]
fn part1_example() {
    assert_eq!(part1(&parse(include_str!("../example.txt"))), 24000);
}

#[test]
fn part2_example() {
    assert_eq!(part2(&parse(include_str!("../example.txt"))), 45000);
}
