use aoc::{bench, get_lines, input_str, stringstuff::CharExt};

// A rock paper scissors game
//
//        Rock
//      /      \
//   Paper  - Scissors
//
// We can treat RPS as a cycle, where each element is a winner over the next
// and a loser to the previous.
//
// Peraphs this function could be better optimized? It's certianly not understandable
fn parse(content: &str) -> Vec<(i32, i32)> {
    get_lines(content)
        .map(|l| (l.chars().next().unwrap(), l.chars().nth(2).unwrap()))
        .map(|(a, b)| (a.letter_to_num(), b.letter_to_num::<i32>() - 23))
        .collect()
}

fn part1(strat: &[(i32, i32)]) -> i32 {
    strat
        .iter()
        .map(|(a, b)| (b + 1, (a - b).rem_euclid(3)))
        .map(|(a, b)| {
            a + match b {
                0 => 3,
                1 => 0,
                2 => 6,
                _ => panic!("bad"),
            }
        })
        .sum()
}

fn part2(strat: &[(i32, i32)]) -> i32 {
    strat
        .iter()
        .map(|(a, b)| {
            (
                a,
                match b {
                    0 => 1,
                    1 => 0,
                    2 => 2,
                    _ => panic!("bad"),
                },
            )
        })
        .map(|(a, b)| {
            (a - b).rem_euclid(3)
                + 1
                + match b {
                    0 => 3,
                    1 => 0,
                    2 => 6,
                    _ => panic!("bad"),
                }
        })
        .sum()
}

fn main() {
    let input = input_str!(2022, 2);
    let strat = bench("Parse", || parse(input));
    let p1 = bench("Part 1", || part1(&strat));
    println!("Part 1: {p1}");
    let p2 = bench("Part 2", || part2(&strat));
    println!("Part 2: {p2}");
}

#[test]
fn part1_example() {
    assert_eq!(part1(&parse(include_str!("../example.txt"))), 15);
}

#[test]
fn part2_example() {
    assert_eq!(part2(&parse(include_str!("../example.txt"))), 12);
}
