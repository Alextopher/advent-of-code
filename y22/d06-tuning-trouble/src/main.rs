use aoc::*;

fn part1(line: &str) -> usize {
    // find the index of first window of 4 unique characters
    let part1 = line
        .as_bytes()
        .windows(4)
        .enumerate()
        .find(|(_, w)| lowercase_all_unique(w.iter().cloned()))
        .unwrap()
        .0;

    part1 + 4
}

fn part2(line: &str) -> usize {
    // groups of 14 characters
    let part2 = line
        .as_bytes()
        .windows(14)
        .enumerate()
        .find(|(_, w)| lowercase_all_unique(w.iter().cloned()))
        .unwrap()
        .0;

    part2 + 14
}

// Since every character is lowercase ASCII we can use a bitset to check if all characters are unique
fn lowercase_all_unique<T: Iterator<Item = u8>>(iter: T) -> bool {
    let mut set = 0;
    for c in iter {
        let bit = 1 << (c - b'a');
        if set & bit != 0 {
            return false;
        }
        set |= bit;
    }
    true
}

fn main() {
    let line = input_str!(2022, 6).lines().next().unwrap();
    let p1 = bench("Part 1", || part1(line));
    println!("Part 1: {p1}");
    let p2 = bench("Part 2", || part2(line));
    println!("Part 2: {p2}");
}

#[test]
fn part1_examples() {
    assert_eq!(part1("mjqjpqmgbljsphdztnvjfqwrcgsmlb"), 7);
    assert_eq!(part1("bvwbjplbgvbhsrlpgdmjqwftvncz"), 5);
    assert_eq!(part1("nppdvjthqldpwncqszvftbrmjlhg"), 6);
    assert_eq!(part1("nznrnfrfntjfmvfwmzdfjlvtqnbhcprsg"), 10);
    assert_eq!(part1("zcfzfwzzqfrljwzlrfnpqdbhtmscgvjw"), 11);
}

#[test]
fn part2_examples() {
    assert_eq!(part2("mjqjpqmgbljsphdztnvjfqwrcgsmlb"), 19);
    assert_eq!(part2("bvwbjplbgvbhsrlpgdmjqwftvncz"), 23);
    assert_eq!(part2("nppdvjthqldpwncqszvftbrmjlhg"), 23);
    assert_eq!(part2("nznrnfrfntjfmvfwmzdfjlvtqnbhcprsg"), 29);
    assert_eq!(part2("zcfzfwzzqfrljwzlrfnpqdbhtmscgvjw"), 26);
}
