use aoc::bench;
use inpt::Inpt;

#[derive(Debug, Inpt, Clone, Copy)]
#[inpt(regex = r"(\d+)-(\d+),(\d+)-(\d+)")]
struct Ranges {
    start1: i32,
    end1: i32,
    start2: i32,
    end2: i32,
}

impl Ranges {
    fn part1(&self) -> bool {
        let r1 = self.start1..=self.end1;
        let r2 = self.start2..=self.end2;

        (r1.contains(&self.start2) && r1.contains(&self.end2))
            || (r2.contains(&self.start1) && r2.contains(&self.end1))
    }

    fn part2(&self) -> bool {
        let r1 = self.start1..=self.end1;
        let r2 = self.start2..=self.end2;

        r1.contains(&self.start2)
            || r1.contains(&self.end2)
            || r2.contains(&self.start1)
            || r2.contains(&self.end1)
    }
}

fn parse(input: &str) -> Vec<Ranges> {
    inpt::inpt::<Vec<Ranges>>(input).unwrap()
}

fn part1(ranges: &[Ranges]) -> usize {
    ranges.iter().filter(|r| r.part1()).count()
}

fn part2(ranges: &[Ranges]) -> usize {
    ranges.iter().filter(|r| r.part2()).count()
}

fn main() {
    let input = aoc::input_str!(2022, 4);
    let ranges = bench("Parse", || parse(input));
    let p1 = bench("Part 1", || part1(&ranges));
    println!("Part 1: {p1}");
    let p2 = bench("Part 2", || part2(&ranges));
    println!("Part 2: {p2}");
}
