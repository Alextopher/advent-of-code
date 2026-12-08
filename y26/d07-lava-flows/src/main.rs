use std::collections::HashMap;

use aoc::{bench, input_str};
use z3::{SatResult, Solver, ast::Int};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Instruction {
    Position(i64, i64),
    Offset(&'static str, i64, i64),
    Between(&'static str, &'static str),
}

// G is +0,-0 from H
// SHOVEL is between F and C
// F is at 9960,13817
fn parse_input(input: &'static str) -> Vec<(&'static str, Instruction)> {
    let mut result: Vec<(&'static str, Instruction)> = input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(|line| {
            let (name, rest) = line
                .split_once(" is ")
                .unwrap_or_else(|| panic!("bad line: {line:?}"));

            let instruction = if let Some(rest) = rest.strip_prefix("at ") {
                let (x, y) = parse_pair(rest);
                Instruction::Position(x, y)
            } else if let Some(rest) = rest.strip_prefix("between ") {
                let (a, b) = rest
                    .split_once(" and ")
                    .unwrap_or_else(|| panic!("bad between: {line:?}"));
                Instruction::Between(a.trim(), b.trim())
            } else if let Some((offset, from)) = rest.split_once(" from ") {
                let (dx, dy) = parse_pair(offset);
                Instruction::Offset(from.trim(), dx, dy)
            } else {
                panic!("unknown instruction: {line:?}");
            };

            (name, instruction)
        })
        .collect();

    result.sort_by_key(|(name, _)| *name);

    result
}

fn parse_pair(s: &str) -> (i64, i64) {
    let (x, y) = s
        .split_once(',')
        .unwrap_or_else(|| panic!("bad coordinate pair: {s:?}"));
    (x.trim().parse().unwrap(), y.trim().parse().unwrap())
}

fn part1(input: &[(&str, Instruction)], target: &str) -> (i64, i64) {
    // use binary search to find the target
    let index = input
        .binary_search_by_key(&target, |(name, _)| *name)
        .unwrap();

    match input.get(index).unwrap().1 {
        Instruction::Position(x, y) => (x, y),
        Instruction::Offset(of, dx, dy) => {
            let (x, y) = part1(input, of);
            (x + dx, y + dy)
        }
        Instruction::Between(a, b) => {
            let (x1, y1) = part1(input, a);
            let (x2, y2) = part1(input, b);
            (x1.midpoint(x2), y1.midpoint(y2))
        }
    }
}

/// Propagate resolves as many points as we can by repeatedly applying the
/// instructions whose inputs are already known.
///
/// All coordinates are multiplied by `scale`, so that midpoints of integer
/// points stay integral.
fn propagate(
    input: &[(&'static str, Instruction)],
    scale: i64,
) -> HashMap<&'static str, (i64, i64)> {
    let mut known: HashMap<&'static str, (i64, i64)> = HashMap::new();

    // Look for 'renames' like
    //   A between B and C
    //   D between C and B
    // therefore A = D. Group the names by their (unordered) endpoints.
    let mut by_endpoints: HashMap<(&'static str, &'static str), Vec<&'static str>> = HashMap::new();
    for &(name, instruction) in input {
        if let Instruction::Between(a, b) = instruction {
            by_endpoints
                .entry((a.min(b), a.max(b)))
                .or_default()
                .push(name);
        }
    }
    let aliases: Vec<Vec<&'static str>> = by_endpoints
        .into_values()
        .filter(|names| names.len() > 1)
        .collect();

    loop {
        let before = known.len();

        // Each constraint can be solved for any one of its points once the
        // others are known, so apply it in whichever direction is possible.
        for &(name, instruction) in input {
            let me = known.get(name).copied();
            match instruction {
                Instruction::Position(x, y) => {
                    known
                        .entry(name)
                        .or_insert((x as i64 * scale, y as i64 * scale));
                }
                Instruction::Offset(of, dx, dy) => {
                    let (dx, dy) = (dx as i64 * scale, dy as i64 * scale);
                    match (me, known.get(of).copied()) {
                        (None, Some((x, y))) => {
                            known.insert(name, (x + dx, y + dy));
                        }
                        (Some((x, y)), None) => {
                            known.insert(of, (x - dx, y - dy));
                        }
                        _ => {}
                    }
                }
                Instruction::Between(a, b) => {
                    match (me, known.get(a).copied(), known.get(b).copied()) {
                        // Midpoint needs an even sum to stay integral at this scale.
                        (None, Some((x1, y1)), Some((x2, y2)))
                            if (x1 + x2) % 2 == 0 && (y1 + y2) % 2 == 0 =>
                        {
                            known.insert(name, ((x1 + x2) / 2, (y1 + y2) / 2));
                        }
                        // name = (a + b) / 2  =>  b = 2 * name - a
                        (Some((mx, my)), Some((x, y)), None) => {
                            known.insert(b, (2 * mx - x, 2 * my - y));
                        }
                        // name = (a + b) / 2  =>  a = 2 * name - b
                        (Some((mx, my)), None, Some((x, y))) => {
                            known.insert(a, (2 * mx - x, 2 * my - y));
                        }
                        _ => {}
                    }
                }
            }
        }

        // If any member of an alias group is known, they all are.
        for names in &aliases {
            if let Some(p) = names.iter().find_map(|n| known.get(n).copied()) {
                for &n in names {
                    known.entry(n).or_insert(p);
                }
            }
        }

        if known.len() == before {
            break;
        }
    }

    known
}

/// Solves the system with every coordinate multiplied by `scale`, returning
/// `None` if there is no integer solution at that scale.
///
/// The axes never interact, so x and y each get their own smaller solver.
fn solve(
    input: &[(&'static str, Instruction)],
    known: &HashMap<&'static str, (i64, i64)>,
    target: &str,
    scale: i64,
) -> Option<(i64, i64)> {
    // Remaining points become integer variables
    // Known points are hard-coded as constants to avoid variables
    let mut vars: HashMap<String, (Int, Int)> = HashMap::new();
    let mut var = |name: &str| -> (Int, Int) {
        if let Some(&(x, y)) = known.get(name) {
            return (Int::from_i64(x), Int::from_i64(y));
        }
        vars.entry(name.to_owned())
            .or_insert_with(|| (Int::new_const(name), Int::new_const(name)))
            .clone()
    };

    let solver_x = Solver::new();
    let solver_y = Solver::new();

    for &(name, instruction) in input {
        let fully_known = match instruction {
            Instruction::Position(..) => true,
            Instruction::Offset(of, ..) => known.contains_key(name) && known.contains_key(of),
            Instruction::Between(a, b) => {
                known.contains_key(name) && known.contains_key(a) && known.contains_key(b)
            }
        };
        if fully_known {
            continue;
        }

        let (x, y) = var(name);
        match instruction {
            Instruction::Position(..) => unreachable!(),
            Instruction::Offset(of, dx, dy) => {
                let (ox, oy) = var(of);
                solver_x.assert(x.eq(ox + dx as i64 * scale));
                solver_y.assert(y.eq(oy + dy as i64 * scale));
            }
            Instruction::Between(a, b) => {
                let (ax, ay) = var(a);
                let (bx, by) = var(b);
                solver_x.assert((x * 2).eq(ax + bx));
                solver_y.assert((y * 2).eq(ay + by));
            }
        }
    }

    if solver_x.check() != SatResult::Sat || solver_y.check() != SatResult::Sat {
        return None;
    }

    let model_x = solver_x.get_model().expect("model");
    let model_y = solver_y.get_model().expect("model");

    let (tx, ty) = var(target);
    let tx = model_x
        .eval(&tx, true)
        .expect("eval")
        .as_i64()
        .expect("i64");

    let ty = model_y
        .eval(&ty, true)
        .expect("eval")
        .as_i64()
        .expect("i64");

    Some((tx / scale, ty / scale))
}

fn part2(input: &[(&'static str, Instruction)], target: &str) -> (i64, i64) {
    let scale = 2;
    let known = propagate(input, scale);

    // Imagine!
    if let Some(&(x, y)) = known.get(target) {
        return (x / scale, y / scale);
    }

    if let Some(p) = solve(input, &known, target, scale) {
        return p;
    }

    panic!("no solution found");
}

fn main() {
    let input = input_str!(2026, 7);

    let input = bench("Parse", || parse_input(input));

    let (x, y) = bench("Part 1", || part1(&input, "SHOVEL"));
    println!("Part 1: {x},{y}");

    let (x, y) = bench("Part 2", || part2(&input, "X"));
    println!("Part 2: {x},{y}");
}
