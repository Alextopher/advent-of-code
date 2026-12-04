use std::ops::BitAnd;

use aoc::{bench, get_lines, input_str};
use itertools::Itertools;

fn get_mask(s: &str) -> u64 {
    s.chars()
        .map(|c| {
            if c.is_ascii_uppercase() {
                c as i32 - 'A' as i32 + 27
            } else {
                c as i32 - 'a' as i32 + 1
            }
        })
        .fold(0, |acc, b| acc | (1 << b))
}

fn part1(content: &str) -> u32 {
    get_lines(content)
        .map(|s| {
            let split = s.split_at(s.len() / 2);
            get_mask(split.0) & get_mask(split.1)
        })
        .map(u64::trailing_zeros)
        .sum()
}

fn part2(content: &str) -> u32 {
    get_lines(content)
        .map(|s| get_mask(&s))
        .chunks(3)
        .into_iter()
        .map(|k| k.fold(u64::MAX, u64::bitand))
        .map(u64::trailing_zeros)
        .sum()
}

fn main() {
    let input = input_str!(2022, 3);
    let p1 = bench("Part 1", || part1(input));
    println!("Part 1: {p1}");
    let p2 = bench("Part 2", || part2(input));
    println!("Part 2: {p2}");
}

#[test]
fn part1_example() {
    assert_eq!(part1(include_str!("../example.txt")), 157);
}

#[test]
fn part2_example() {
    assert_eq!(part2(include_str!("../example.txt")), 70);
}
