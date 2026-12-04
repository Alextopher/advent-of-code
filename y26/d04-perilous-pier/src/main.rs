use aoc::input_str;
use itertools::Itertools;

fn solve_barcode(line: &[u8]) -> Option<usize> {
    (1..=line.len()).find(|&n| {
        (0..n).all(|r| {
            line[r..]
                .iter()
                .step_by(n)
                .filter(|&&c| c != b'?')
                .all_equal()
        })
    })
}

fn part1(input: &[u8]) -> usize {
    input.split(|&c| c == b'\n').filter_map(solve_barcode).sum()
}

fn part2(input: &[u8]) -> usize {
    let barcode: Vec<u8> = input
        .iter()
        .copied()
        .filter(|c| !c.is_ascii_whitespace())
        .collect();

    solve_barcode(&barcode).unwrap_or(0)
}

use std::hint::black_box;
use std::time::Instant;

fn time<T>(label: &str, f: impl Fn() -> T) -> T {
    const N: u32 = 1000;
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
                solve_barcode(input.as_bytes()),
                Some(expected),
                "input: {input}"
            );
        }
    }

    #[test]
    fn part2() {
        let input = "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";

        assert_eq!(solve_barcode(input.as_bytes()), Some(16), "input: {input}");
    }
}
