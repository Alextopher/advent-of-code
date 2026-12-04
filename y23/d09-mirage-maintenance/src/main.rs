use aoc::{bench, input_str};

fn diff(sequence: &[i32]) -> Vec<i32> {
    sequence.windows(2).map(|w| w[1] - w[0]).collect()
}

fn zipped(sequence: &[i32]) -> (i32, i32) {
    if sequence.iter().copied().all(|n| n == 0) {
        return (0, 0);
    }

    let (first, last) = zipped(&diff(sequence));
    (
        sequence.first().unwrap() - first,
        sequence.last().unwrap() + last,
    )
}

fn parse(input: &str) -> Vec<Vec<i32>> {
    input
        .lines()
        .map(|line| {
            line.split_whitespace()
                .map(|n| n.parse::<i32>().unwrap())
                .collect()
        })
        .collect()
}

fn part1(sequences: &[Vec<i32>]) -> i32 {
    sequences.iter().map(|s| zipped(s).1).sum()
}

fn part2(sequences: &[Vec<i32>]) -> i32 {
    sequences.iter().map(|s| zipped(s).0).sum()
}

pub fn main() {
    let input: &str = input_str!(2023, 9);
    let sequences = bench("Parse", || parse(input));

    let p1 = bench("Part 1", || part1(&sequences));
    println!("Part 1: {p1}");

    let p2 = bench("Part 2", || part2(&sequences));
    println!("Part 2: {p2}");
}

#[test]
fn test_example() {
    // 0 3 6 9 12 15 -> -3, 18
    let numbers = vec![0, 3, 6, 9, 12, 15];
    assert_eq!(zipped(&numbers), (-3, 18));

    // 1 3 6 10 15 21 -> 0, 28
    let numbers = vec![1, 3, 6, 10, 15, 21];
    assert_eq!(zipped(&numbers), (0, 28));

    // 10 13 16 21 30 45 -> 5 ,68
    let numbers = vec![10, 13, 16, 21, 30, 45];
    assert_eq!(zipped(&numbers), (5, 68));
}
