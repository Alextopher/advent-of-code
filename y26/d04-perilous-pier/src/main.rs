use aoc::input_str;

fn part1_inner(line: &[u8]) -> Option<usize> {
    'length: for length in 1..=line.len() {
        let mut instructions = vec![b'?'; length];
        for (i, &c) in line.iter().enumerate().filter(|(_, c)| **c != b'?') {
            let m = i % length;
            if instructions[m] == b'?' {
                instructions[m] = c;
            } else if instructions[m] != c {
                continue 'length;
            }
        }
        return Some(instructions.len());
    }
    None
}

fn part1(input: &[u8]) -> usize {
    input
        .split(|&c| c == b'\n')
        .map(part1_inner)
        .flatten()
        .sum()
}

fn part2(input: &[u8]) -> usize {
    let barcode: Vec<u8> = input
        .iter()
        .copied()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();
    part1_inner(&barcode).unwrap_or(0)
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
    let input = input_str!(2026, 4);

    let p1 = time("Part 1", || part1(black_box(input.as_bytes())));
    println!("Part 1: {p1}");

    let p2 = time("Part 2", || part2(black_box(input.as_bytes())));
    println!("Part 2: {p2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let inputs = [
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1),
        ];
        for (input, expected) in inputs {
            assert_eq!(
                part1_inner(input.as_bytes()),
                Some(expected),
                "input: {input}"
            );
        }
    }
}
