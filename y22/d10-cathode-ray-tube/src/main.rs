use aoc::*;

enum Instruction {
    Noop(),
    AddX(i32),
}

fn parse(input: &str) -> Vec<Instruction> {
    // each line is either "noop" or it's "addx num" where num can be negative
    let mut instructions = vec![];

    for line in get_lines(input) {
        let mut parts = line.split_whitespace();
        let instruction = parts.next().unwrap();

        if instruction == "noop" {
            instructions.push(Instruction::Noop());
        } else {
            let num = parts.next().unwrap().parse::<i32>().unwrap();
            instructions.push(Instruction::Noop());
            instructions.push(Instruction::AddX(num));
        }
    }

    instructions
}

fn part1(instructions: &[Instruction]) -> i32 {
    // 20th, 60th, 100th, 140th, 180th, and 220th cycle
    let mut cycle = 1;
    let mut acc = 1;
    let mut index = 0;

    let mut score = 0;

    loop {
        if [20, 60, 100, 140, 180, 220].contains(&cycle) {
            score += acc * cycle;
        }

        if index == instructions.len() {
            break;
        }

        let instruction = &instructions[index];

        match instruction {
            Instruction::Noop() => {
                index += 1;
            }
            Instruction::AddX(num) => {
                acc += num;
                index += 1;
            }
        }

        cycle += 1;
    }

    score
}

fn part2(instructions: &[Instruction]) -> String {
    let mut screen = String::new();

    let mut acc = 1;
    let mut cycle = 0;
    let mut index = 0;

    loop {
        let instruction = &instructions[index % instructions.len()];

        let width: i32 = cycle % 40;
        let height: i32 = cycle / 40;

        if height == 6 {
            break;
        }

        if width == 0 && cycle > 0 {
            screen.push('\n');
        }

        // if cycle is within 1 of acc print "#" else print " "
        if (acc - width).abs() <= 1 {
            screen.push('#');
        } else {
            screen.push(' ');
        }

        if let Instruction::AddX(num) = instruction {
            acc += num;
        }

        cycle += 1;
        index += 1;
    }

    screen
}

fn main() {
    let input = input_str!(2022, 10);
    let instructions = bench("Parse", || parse(input));
    let p1 = bench("Part 1", || part1(&instructions));
    println!("Part 1: {p1}");
    let p2 = bench("Part 2", || part2(&instructions));
    println!("Part 2:\n{p2}");
}

#[test]
fn part1_example() {
    assert_eq!(part1(&parse(include_str!("../example.txt"))), 13140);
}
