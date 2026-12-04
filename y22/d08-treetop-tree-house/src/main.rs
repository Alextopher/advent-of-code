use aoc::{bench, get_lines, input_str};
use itertools::Itertools;

// need to read a square input
fn parse(content: &str) -> Vec<Vec<i32>> {
    get_lines(content)
        .map(|line| line.chars().map(|c| c as i32 - '0' as i32).collect())
        .collect()
}

#[allow(clippy::needless_range_loop)]
fn part1(forest: &[Vec<i32>]) -> usize {
    let width = forest[0].len();
    let height = forest.len();

    let mut visible = vec![vec![false; width]; height];

    for x in 0..width {
        let mut last = -1;
        for y in 0..height {
            if forest[y][x] > last {
                last = forest[y][x];
                visible[y][x] = true;
            }
        }

        // loop backwards
        last = -1;
        for y in (0..height).rev() {
            if forest[y][x] > last {
                last = forest[y][x];
                visible[y][x] = true;
            }
        }
    }

    // other way
    for y in 0..height {
        let mut last = -1;
        for x in 0..width {
            if forest[y][x] > last {
                last = forest[y][x];
                visible[y][x] = true;
            }
        }

        // loop backwards
        last = -1;
        for x in (0..width).rev() {
            if forest[y][x] > last {
                last = forest[y][x];
                visible[y][x] = true;
            }
        }
    }

    // count the number of visible trees
    visible
        .iter()
        .map(|row| row.iter().filter(|&&visible| visible).count())
        .sum::<usize>()
}

fn part2(forest: &[Vec<i32>]) -> i32 {
    let width = forest[0].len();
    let height = forest.len();

    let mut best = 0;

    // for each tree
    for (x, y) in (1..width - 1).cartesian_product(1..height - 1) {
        // count visible trees in each direction
        let h = forest[y][x];

        // Count the number of trees that can be seen from the current tree
        let mut up = 0;
        for y2 in (0..y).rev() {
            if forest[y2][x] >= h {
                up += 1;
                break;
            }
            up += 1;
        }

        let mut down = 0;
        for y2 in y + 1..height {
            if forest[y2][x] >= h {
                down += 1;
                break;
            }
            down += 1;
        }

        let mut left = 0;
        for x2 in (0..x).rev() {
            if forest[y][x2] >= h {
                left += 1;
                break;
            }
            left += 1;
        }

        let mut right = 0;
        for x2 in x + 1..width {
            if forest[y][x2] >= h {
                right += 1;
                break;
            }
            right += 1;
        }

        best = best.max(up * down * left * right);
    }

    best
}

fn main() {
    let input = input_str!(2022, 8);
    let forest = bench("Parse", || parse(input));
    let p1 = bench("Part 1", || part1(&forest));
    println!("Part 1: {p1}");
    let p2 = bench("Part 2", || part2(&forest));
    println!("Part 2: {p2}");
}

#[test]
fn part1_example() {
    assert_eq!(part1(&parse(include_str!("../example.txt"))), 21);
}

#[test]
fn part2_example() {
    assert_eq!(part2(&parse(include_str!("../example.txt"))), 8);
}
