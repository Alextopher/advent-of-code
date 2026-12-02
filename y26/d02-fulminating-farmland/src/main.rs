#![feature(test)]
extern crate test;

use aoc::input_str;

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

fn part1(input: &str) -> usize {
    let mut current = 0;
    let mut total = 0usize;
    for &b in input.as_bytes() {
        let next = INDEX[b as usize];
        total += DISTANCES[current][next] as usize;
        current = next;
    }
    total
}

fn part2(input: &str) -> usize {
    let mut seen = [false; 6];
    let mut distance = 0;

    for &b in input.as_bytes() {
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

fn main() {
    let input = input_str!(2026, 2).trim();

    let start = std::time::Instant::now();
    println!("Part 1: {}", part1(input));
    println!("Time: {:?}", start.elapsed());

    let start = std::time::Instant::now();
    println!("Part 2: {}", part2(input));
    println!("Time: {:?}", start.elapsed());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("obbvb"), 16);
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn test_answers() {
        let input = input_str!(2026, 2).trim();
        assert_eq!(part1(input), 3362);
        assert_eq!(part2(input), 5509);
    }
}
