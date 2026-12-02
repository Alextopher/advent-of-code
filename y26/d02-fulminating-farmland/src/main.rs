use aoc::input_str;

fn part1(input: &str) -> usize {
    let mut roygbv = "roygbv".chars().cycle().enumerate().skip(1);

    let mut pos = 0;
    for c in input.chars().filter(|c| "roygbv".contains(*c)) {
        if let Some((i, _)) = roygbv.by_ref().find(|(_, d)| c == *d) {
            pos = i;
        }
    }

    pos
}

fn part2(input: &str) -> usize {
    // every repeated color grants us 6 distance
    let mut distance = 0;
    let mut happens_at_least_once = [false; 6];

    let c_to_i = |c: char| "roygbv".chars().position(|d| c == d).unwrap();
    for c in input.chars().filter(|c| "roygbv".contains(*c)) {
        if happens_at_least_once[c_to_i(c)] {
            distance += 6;
        }
        happens_at_least_once[c_to_i(c)] = true;
    }

    let i_to_c = |i: usize| "roygbv".chars().nth(i).unwrap();
    // convert happens_at_least_once to a string
    let mut remaining = happens_at_least_once
        .iter()
        .enumerate()
        .filter(|(_, b)| **b)
        .map(|(i, _)| i_to_c(i));

    // the chars after the 1st need to be reversed
    // so "roygbv" becomes "rvbgyo"
    let reordered: String = remaining
        .by_ref()
        .next()
        .into_iter()
        .chain(remaining.rev())
        .collect();

    distance + part1(&reordered)
}

fn main() {
    let input = input_str!(2026, 2);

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

        let input = input_str!(2026, 2);
        assert!(part2(input) > 3362);
    }
}
