use std::collections::VecDeque;

use aoc::*;
use inpt::Inpt;
use itertools::Itertools;

// move 4 from 9 to 6
#[derive(Debug, Clone, Copy, PartialEq, Eq, Inpt)]
#[inpt(regex = r"move (\d+) from (\d+) to (\d+)")]
struct Input {
    count: usize,
    from: usize,
    to: usize,
}

type Stacks = Vec<VecDeque<char>>;

fn parse(content: &str, stacks: usize) -> (Stacks, Vec<Input>) {
    let mut lines = aoc::get_lines(content).peekable();

    let mut stacks: Stacks = (0..stacks).map(|_| VecDeque::new()).collect();

    //             [C]         [N] [R]
    // [J] [T]     [H]         [P] [L]
    // [F] [S] [T] [B]         [M] [D]
    // [C] [L] [J] [Z] [S]     [L] [B]
    // [N] [Q] [G] [J] [J]     [F] [F] [R]
    // [D] [V] [B] [L] [B] [Q] [D] [M] [T]
    // [B] [Z] [Z] [T] [V] [S] [V] [S] [D]
    // [W] [P] [P] [D] [G] [P] [B] [P] [V]
    //  1   2   3   4   5   6   7   8   9
    lines
        .by_ref()
        .map_while(|line| if line.is_empty() { None } else { Some(line) })
        .for_each(|line| {
            line.chars().enumerate().for_each(|(i, c)| {
                // we only care about positions 1, 5, 9, etc.
                if i % 4 == 1 && c != ' ' {
                    stacks[i / 4].push_front(c);
                }
            });
        });

    let instructions = lines
        .map(|line| inpt::inpt::<Input>(&line).unwrap())
        .collect_vec();

    (stacks, instructions)
}

fn part1(stacks: &Stacks, instructions: &[Input]) -> String {
    let mut stacks = stacks.clone();

    instructions.iter().for_each(|Input { count, from, to }| {
        let (from, to) = stacks.get_mut_2(from - 1, to - 1);
        let idx = from.len() - count;

        to.extend(from.drain(idx..).rev());
    });

    // skim off the top of each stack
    stacks.iter().map(|s| s.back().unwrap()).join("")
}

fn part2(stacks: &Stacks, instructions: &[Input]) -> String {
    let mut stacks = stacks.clone();

    instructions.iter().for_each(|Input { count, from, to }| {
        let (from, to) = stacks.get_mut_2(from - 1, to - 1);
        let idx = from.len() - count;

        to.extend(from.drain(idx..));
    });

    // skim off the top of each stack
    stacks.iter().map(|s| s.back().unwrap()).join("")
}

fn main() {
    let input = input_str!(2022, 5);
    let (stacks, instructions) = bench("Parse", || parse(input, 9));
    let p1 = bench("Part 1", || part1(&stacks, &instructions));
    println!("Part 1: {p1}");
    let p2 = bench("Part 2", || part2(&stacks, &instructions));
    println!("Part 2: {p2}");
}

#[test]
fn part1_example() {
    let (stacks, instructions) = parse(include_str!("../example.txt"), 3);
    assert_eq!(part1(&stacks, &instructions), "CMZ");
}

#[test]
fn part2_example() {
    let (stacks, instructions) = parse(include_str!("../example.txt"), 3);
    assert_eq!(part2(&stacks, &instructions), "MCD");
}
