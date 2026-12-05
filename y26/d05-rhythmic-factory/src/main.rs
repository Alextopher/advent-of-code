use aoc::{bench, input_str};
use itertools::*;

const MAX_DISPLAY: usize = 10_000;

#[derive(Debug, Clone, PartialEq, Eq)]
enum Instructions {
    Push(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

//[/3] [7] [*9] [0->1] [9] [*6] [bksp] [1->9] [oct]
fn parse_input(input: &str) -> Vec<Instructions> {
    input
        .split_ascii_whitespace()
        .filter_map(|s| s.strip_prefix('[')?.strip_suffix(']'))
        .map(|s| match s {
            "bksp" => Instructions::Bksp,
            "oct" => Instructions::Oct,
            _ => {
                if let Ok(num) = s.parse::<usize>() {
                    Instructions::Push(num)
                } else if let Some(n) = s.strip_prefix('*') {
                    Instructions::Multiply(n.parse().expect("bad multiply operand"))
                } else if let Some(n) = s.strip_prefix('/') {
                    Instructions::Divide(n.parse().expect("bad divide operand"))
                } else if let Some((from, to)) = s.split_once("->") {
                    Instructions::Replace(
                        from.parse().expect("bad replace source"),
                        to.parse().expect("bad replace target"),
                    )
                } else {
                    panic!("unknown instruction: [{s}]")
                }
            }
        })
        .collect()
}

// converts a decimal number to an octal number
// WITHOUT using a string method, merely arithmetic
fn oct(mut n: usize) -> usize {
    let mut result = 0;
    let mut place = 1;
    // do-while so that 0 still yields one digit
    loop {
        result += n % 8 * place;
        place *= 10;
        n /= 8;
        if n == 0 {
            break result;
        }
    }
}

// replaces decimal digits in a number
// WITHOUT using a string method, merely arithmetic
fn replace(mut n: usize, from: usize, to: usize) -> usize {
    let mut result = 0;
    let mut place = 1;
    // do-while so that a display of 0 still has one digit to replace
    loop {
        let digit = match n % 10 {
            d if d == from => to,
            d => d,
        };
        result += digit * place;
        place *= 10;
        n /= 10;
        if n == 0 {
            break result;
        }
    }
}

fn op(display: usize, inst: &Instructions) -> Option<usize> {
    let ans = match inst {
        Instructions::Push(num) => display * 10 + num,
        Instructions::Multiply(num) => display * num,
        Instructions::Divide(num) => display / num,
        Instructions::Replace(from, to) => replace(display, *from, *to),
        Instructions::Oct => oct(display),
        Instructions::Bksp => display / 10,
    };

    // we don't support more than 4 digits
    (ans < MAX_DISPLAY).then(|| ans)
}

fn solve(instructions: &[Instructions], steps: impl IntoIterator) -> usize {
    // displays are always < MAX_DISPLAY so a flat table isn't too big
    let mut seen = [false; MAX_DISPLAY];
    seen[0] = true;

    let mut sum = 0;
    let mut layer = vec![0];
    let mut next = Vec::new();

    for _ in steps {
        next.clear();
        for (&display, inst) in layer.iter().cartesian_product(instructions) {
            if let Some(n) = op(display, inst) {
                if !std::mem::replace(&mut seen[n], true) {
                    sum += n;
                    next.push(n);
                }
            }
        }

        if next.is_empty() {
            break;
        }

        std::mem::swap(&mut layer, &mut next);
    }

    sum
}

fn part1(instructions: &[Instructions]) -> usize {
    solve(instructions, 0..3)
}

fn part2(instructions: &[Instructions]) -> usize {
    solve(instructions, 0..)
}

fn main() {
    let input = input_str!(2026, 5);
    let instructions = bench("Parse", || parse_input(input));

    let p1 = bench("Part 1", || part1(&instructions));
    println!("Part 1: {p1}");

    let p2 = bench("Part 2", || part2(&instructions));
    println!("Part 2: {p2}");
}

#[test]
fn example() {
    let example = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    let instructions = parse_input(example);
    let part1 = part1(&instructions);
    let part2 = part2(&instructions);
    assert_eq!(part1, 4268);
    assert_eq!(part2, 35332647);
}
