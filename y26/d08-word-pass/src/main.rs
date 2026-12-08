use aoc::{bench, input_str};

// Seed: bckpswvt
// Password start: 1227
// Password length: 16
#[derive(Debug, Clone, Copy)]
struct Challenge {
    seed: &'static [u8],
    start: usize,
    len: usize,
}

impl Challenge {
    fn new(input: &'static str) -> Self {
        let mut lines = input.lines();
        let seed = lines
            .next()
            .unwrap()
            .trim_start_matches("Seed: ")
            .as_bytes();
        let start = lines
            .next()
            .unwrap()
            .trim_start_matches("Password start: ")
            .parse()
            .unwrap();
        let len = lines
            .next()
            .unwrap()
            .trim_start_matches("Password length: ")
            .parse()
            .unwrap();

        Self { seed, start, len }
    }
}

fn part1(challenge: &Challenge) -> String {
    let mut result: Vec<u8> = challenge.seed.to_vec();
    let mut index = 1;
    while result.len() < challenge.start + challenge.len + 1 {
        result.reserve(index);
        for i in (index - 1..index - 1 + index).rev() {
            result.push(result.get(i).copied().unwrap());
        }
        index += 1;
    }

    let result = &result[challenge.start - 1..challenge.start + challenge.len - 1];
    String::from_utf8(result.to_vec()).unwrap()
}

/// The start of the k-th appended block (k >= 1) which itself is `k` bytes long
/// this is the sum of the first `k` natural numbers + size of the input
fn block_start(seed_len: usize, k: usize) -> usize {
    seed_len + k * (k - 1) / 2
}

/// Returns the byte at the given position without building the full sequence
fn byte_at(seed: &[u8], pos: usize) -> u8 {
    if pos < seed.len() {
        return seed[pos];
    }

    // Block k starts at offset 1 + 2 + ... + (k-1) = k(k-1)/2
    // find k such that k(k-1)/2 <= offset:
    // k(k-1)/2 = offset
    // k^2 - k - 2*offset = 0
    // k = (1 + sqrt(1 + 8*offset)) / 2
    let offset = pos - seed.len();
    let k = (1 + (1 + 8 * offset).isqrt()) / 2;

    debug_assert!(block_start(seed.len(), k) <= pos && block_start(seed.len(), k + 1) > pos);

    // Block k is the reverse of [k-1, 2k-1), so its j-th byte is at 2k-2-j.
    let j = pos - block_start(seed.len(), k);
    byte_at(seed, 2 * k - 2 - j)
}

fn part2(challenge: &Challenge) -> String {
    // `start` is 1-indexed.
    let first = challenge.start - 1;
    let bytes: Vec<u8> = (first..first + challenge.len)
        .map(|pos| byte_at(challenge.seed, pos))
        .collect();
    String::from_utf8(bytes).unwrap()
}

fn main() {
    let input = input_str!(2026, 8);

    let mut challenge = bench("Parse", || Challenge::new(input));

    let result = bench("Part 1", || part1(&challenge));
    println!("Part 1: {result}");

    challenge.start += 100000000000000;
    let result = bench("Part 2", || part2(&challenge));
    println!("Part 2: {result}");
}

#[test]
fn example() {
    let input = "Seed: abcde\nPassword start: 60\nPassword length: 8";
    let mut challenge = Challenge::new(input);

    assert_eq!(part1(&challenge), "dceacbed");

    challenge.start += 100000000000000;
    assert_eq!(part2(&challenge), "edebcaac");
}

#[test]
fn part2_matches_part1() {
    for start in 1..300 {
        let input = format!("Seed: abcde\nPassword start: {start}\nPassword length: 8");
        let challenge = Challenge::new(Box::leak(input.into_boxed_str()));
        assert_eq!(part1(&challenge), part2(&challenge), "start={start}");
    }
}
