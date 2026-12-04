#![feature(test)]
extern crate test;

use aoc::input_str;

// part 1
fn part1(b: &[u8]) -> usize {
    6 * b
        .chunks(255)
        .zip(b[1..].chunks(255))
        .fold((b[0] == b'r') as usize, |s, (p, c)| {
            s + p.iter().zip(c).fold(0u8, |a, (&p, &c)| {
                a + ((c.wrapping_mul(101) ^ 245) < (p ^ 26).wrapping_mul(99)) as u8
            }) as usize
        })
        + (38801460 >> (b[b.len() - 1] & 28) & 7)
}

/// Position of a color in "roygbv".
fn index(c: u8) -> usize {
    match c {
        b'r' => 0,
        b'o' => 1,
        b'y' => 2,
        b'g' => 3,
        b'b' => 4,
        b'v' => 5,
        _ => unreachable!("invalid color {}", c as char),
    }
}

fn part1_humanized(b: &[u8]) -> usize {
    let mut full_laps = 0;

    // if the first color is red, we need to wrap around once
    if b[0] == b'r' {
        full_laps += 1;
    }

    // Between each pair of neighbouring colors: if the next color is at or
    // before the previous one, we must wrap around past violet to reach it.
    for i in 1..b.len() {
        let prev = index(b[i - 1]);
        let next = index(b[i]);
        if next <= prev {
            full_laps += 1;
        }
    }

    // After the last full lap, we've ended back at red. The remaining steps are
    // just how far the last color is from red.
    let last = b[b.len() - 1];
    let remainder = index(last);

    6 * full_laps + remainder
}

/// Maps a color byte to its index in "roygbv"
const INDEX: [usize; 256] = {
    let colors = *b"roygbv";
    let mut table = [0usize; 256];
    let mut i = 0;
    while i < 6 {
        table[colors[i] as usize] = i;
        i += 1;
    }
    table
};

/// 6x6 table indexed by [prev_index][next_index]
const DISTANCES: [[u8; 6]; 6] = {
    let mut table = [[0u8; 6]; 6];
    let mut i = 0;
    while i < 6 {
        let mut j = 0;
        while j < 6 {
            table[i][j] = if i == j {
                6
            } else if i < j {
                (j - i) as u8
            } else {
                (6 - (i - j)) as u8
            };
            j += 1;
        }
        i += 1;
    }
    table
};

fn part2(input: &[u8]) -> usize {
    let mut seen = [false; 6];
    let mut distance = 0;

    for &b in input {
        let i = INDEX[b as usize];
        if seen[i] {
            distance += 6;
        } else {
            seen[i] = true;
        }
    }

    // Visit the seen colors: the first one, then the rest in reverse,
    // so "roygbv" becomes "rvbgyo".
    let first = seen.iter().position(|&s| s);
    let rest_start = first.map_or(6, |f| f + 1);
    let order = first
        .into_iter()
        .chain((rest_start..6).rev().filter(|&i| seen[i]));

    let mut current = 0;
    for i in order {
        distance += DISTANCES[current][i] as usize;
        current = i;
    }
    distance
}

use std::hint::black_box;
use std::time::Instant;

fn time<T>(label: &str, f: impl Fn() -> T) -> T {
    const N: u32 = 10_000;
    let result = f(); // warm-up, and gives us the answer
    let start = Instant::now();
    for _ in 0..N {
        black_box(f());
    }
    println!("{label}: {:?}/iter", start.elapsed() / N);
    result
}

fn main() {
    let input = input_str!(2026, 2).trim().as_bytes();

    let p1 = time("Part 1", || part1(black_box(input)));
    println!("Part 1: {p1}");

    let p1_humanized = time("Part 1 (humanized)", || part1_humanized(black_box(input)));
    println!("Part 1 (humanized): {p1_humanized}");

    let p2 = time("Part 2", || part2(black_box(input)));
    println!("Part 2: {p2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[bench]
    fn bench_part1(b: &mut test::Bencher) {
        let input = input_str!(2026, 2).trim().as_bytes();
        b.iter(|| part1(std::hint::black_box(input)));
    }

    #[bench]
    fn bench_part1_humanized(b: &mut test::Bencher) {
        let input = input_str!(2026, 2).trim().as_bytes();
        b.iter(|| part1_humanized(std::hint::black_box(input)));
    }

    #[test]
    fn test_part1() {
        let inputs = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35),
        ];

        for (input, expected) in inputs {
            assert_eq!(
                part1(input.as_bytes()),
                expected,
                "part1({}) = {}",
                input,
                expected
            );
            assert_eq!(
                part1_humanized(input.as_bytes()),
                expected,
                "part1_humanized({}) = {}",
                input,
                expected
            );
        }
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(b"rybryb"), 32);
        assert_eq!(part2(b"vrvbvg"), 33);
        assert_eq!(part2(b"groovyyoyo"), 55);
        assert_eq!(part2(b"roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn test_answers() {
        let input = input_str!(2026, 2).trim().as_bytes();
        assert_eq!(part1(input), 3362);
        assert_eq!(part1_humanized(input), 3362);
        assert_eq!(part2(input), 5509);
    }
}
