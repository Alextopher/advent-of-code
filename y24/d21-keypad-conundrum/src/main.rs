use std::collections::HashMap;
use std::hash::{Hash, Hasher};

use aoc::{bench, input_str};

// +---+---+---+
// | 7 | 8 | 9 |
// +---+---+---+
// | 4 | 5 | 6 |
// +---+---+---+
// | 1 | 2 | 3 |
// +---+---+---+
//     | 0 | A |
//     +---+---+

// The variants are in the order of KEYPAD_POSITIONS, so `Keypad as usize` is
// the index into it and into the rows/columns of KEYPAD_PATHS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Keypad {
    Zero,
    One,
    Two,
    Three,
    Four,
    Five,
    Six,
    Seven,
    Eight,
    Nine,
    A,
}

impl From<u8> for Keypad {
    fn from(b: u8) -> Self {
        match b {
            b'0' => Self::Zero,
            b'1' => Self::One,
            b'2' => Self::Two,
            b'3' => Self::Three,
            b'4' => Self::Four,
            b'5' => Self::Five,
            b'6' => Self::Six,
            b'7' => Self::Seven,
            b'8' => Self::Eight,
            b'9' => Self::Nine,
            b'A' => Self::A,
            _ => unreachable!(),
        }
    }
}

// (row, col) of each key, indexed by `Keypad as usize`, with the top-left of
// the pad as the origin.
const KEYPAD_POSITIONS: [(i8, i8); 11] = [
    (3, 1), // 0
    (2, 0), // 1
    (2, 1), // 2
    (2, 2), // 3
    (1, 0), // 4
    (1, 1), // 5
    (1, 2), // 6
    (0, 0), // 7
    (0, 1), // 8
    (0, 2), // 9
    (3, 2), // A
];
const KEYPAD_GAP: (i8, i8) = (3, 0);

static KEYPAD_PATHS: [[Candidates; 11]; 11] = build_table(&KEYPAD_POSITIONS, KEYPAD_GAP);

// keypad_paths returns the directional presses (each ending in A) needed to
// move from `from` to `to` on the numeric keypad and press it.
fn keypad_paths(from: Keypad, to: Keypad) -> &'static [Path] {
    KEYPAD_PATHS[from as usize][to as usize].as_slice()
}

//     +---+---+
//     | ^ | A |
// +---+---+---+
// | < | v | > |
// +---+---+---+
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Directional {
    A,
    Up,
    Down,
    Left,
    Right,
}

// (row, col) of each key, indexed by `Directional as usize`, with the top-left
// of the pad as the origin.
const DIRECTIONAL_POSITIONS: [(i8, i8); 5] = [
    (0, 2), // A
    (0, 1), // Up
    (1, 1), // Down
    (1, 0), // Left
    (1, 2), // Right
];
const DIRECTIONAL_GAP: (i8, i8) = (0, 0);

static DIRECTIONAL_PATHS: [[Candidates; 5]; 5] =
    build_table(&DIRECTIONAL_POSITIONS, DIRECTIONAL_GAP);

// directional_paths returns the directional presses (each ending in A) needed
// to move from `from` to `to` on the directional keypad and press it.
fn directional_paths(from: Directional, to: Directional) -> &'static [Path] {
    DIRECTIONAL_PATHS[from as usize][to as usize].as_slice()
}

// The longest path on either pad: 3 moves + 2 moves + the final A.
const MAX_PATH: usize = 6;

// A sequence of directional presses, stored inline so it can be built in a
// const context. Unused slots are ignored by Eq and Hash.
#[derive(Debug, Clone, Copy)]
struct Path {
    keys: [Directional; MAX_PATH],
    len: u8,
}

impl Path {
    const EMPTY: Self = Self {
        keys: [Directional::A; MAX_PATH],
        len: 0,
    };

    const fn push(mut self, key: Directional) -> Self {
        assert!((self.len as usize) < MAX_PATH, "path exceeds MAX_PATH");
        self.keys[self.len as usize] = key;
        self.len += 1;
        self
    }

    fn as_slice(&self) -> &[Directional] {
        &self.keys[..self.len as usize]
    }
}

impl PartialEq for Path {
    fn eq(&self, other: &Self) -> bool {
        self.as_slice() == other.as_slice()
    }
}

impl Eq for Path {}

impl Hash for Path {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.as_slice().hash(state);
    }
}

// The (at most two) shortest ways to travel between a pair of keys.
#[derive(Debug, Clone, Copy)]
struct Candidates {
    paths: [Path; 2],
    len: u8,
}

impl Candidates {
    const EMPTY: Self = Self {
        paths: [Path::EMPTY; 2],
        len: 0,
    };

    const fn push(mut self, path: Path) -> Self {
        assert!(self.len < 2, "more than two candidate paths");
        self.paths[self.len as usize] = path;
        self.len += 1;
        self
    }

    fn as_slice(&self) -> &[Path] {
        &self.paths[..self.len as usize]
    }
}

// build_path returns `first.1` presses of `first.0`, then `second.1` presses
// of `second.0`, then A.
const fn build_path(first: (Directional, u8), second: (Directional, u8)) -> Path {
    let mut path = Path::EMPTY;
    let mut i = 0;
    while i < first.1 {
        path = path.push(first.0);
        i += 1;
    }
    let mut i = 0;
    while i < second.1 {
        path = path.push(second.0);
        i += 1;
    }
    path.push(Directional::A)
}

// candidates returns the directional presses (each ending in A) needed to move
// an arm from position `from` to `to` without crossing `gap`, and press it.
const fn candidates(from: (i8, i8), to: (i8, i8), gap: (i8, i8)) -> Candidates {
    let (r1, c1) = from;
    let (r2, c2) = to;

    let vertical = if r2 > r1 {
        Directional::Down
    } else {
        Directional::Up
    };
    let horizontal = if c2 > c1 {
        Directional::Right
    } else {
        Directional::Left
    };
    let dr = (r2 - r1).unsigned_abs();
    let dc = (c2 - c1).unsigned_abs();

    let mut out = Candidates::EMPTY;

    // horizontal first: the corner is (r1, c2)
    if !(r1 == gap.0 && c2 == gap.1) {
        out = out.push(build_path((horizontal, dc), (vertical, dr)));
    }

    // vertical first: the corner is (r2, c1). If either leg is empty this is
    // the same path as above, so skip it.
    if !(r2 == gap.0 && c1 == gap.1) && dr != 0 && dc != 0 {
        out = out.push(build_path((vertical, dr), (horizontal, dc)));
    }

    out
}

// build_table computes `candidates` for every ordered pair of keys.
const fn build_table<const N: usize>(
    positions: &[(i8, i8); N],
    gap: (i8, i8),
) -> [[Candidates; N]; N] {
    let mut table = [[Candidates::EMPTY; N]; N];
    let mut from = 0;
    while from < N {
        let mut to = 0;
        while to < N {
            table[from][to] = candidates(positions[from], positions[to], gap);
            to += 1;
        }
        from += 1;
    }
    table
}

fn cost(cache: &mut HashMap<(Path, usize), usize>, path: Path, depth: usize) -> usize {
    if depth == 0 {
        return 1;
    }

    if let Some(&c) = cache.get(&(path, depth)) {
        return c;
    }

    let mut acc = 0;
    let mut prev = Directional::A;
    for &key in path.as_slice() {
        let min_cost = directional_paths(prev, key)
            .iter()
            .map(|&p| cost(cache, p, depth - 1))
            .min()
            .unwrap();

        acc += min_cost;
        prev = key;
    }

    cache.insert((path, depth), acc);
    acc
}

fn code_cost(cache: &mut HashMap<(Path, usize), usize>, code: [Keypad; 5], depth: usize) -> usize {
    let mut acc = 0;
    let mut prev = Keypad::A;
    for key in code {
        let min_cost = keypad_paths(prev, key)
            .iter()
            .map(|&p| cost(cache, p, depth - 1))
            .min()
            .unwrap();
        acc += min_cost;
        prev = key;
    }
    acc
}

fn solve<const N: usize>(codes: &[([Keypad; 5], usize)]) -> usize {
    let mut cache = HashMap::new();
    codes
        .into_iter()
        .map(|(code, number)| code_cost(&mut cache, *code, 2 + N) * number)
        .sum()
}

fn parse(input: &str) -> Vec<([Keypad; 5], usize)> {
    input.lines().map(parse_code).collect()
}

fn parse_code(input: &str) -> ([Keypad; 5], usize) {
    let mut code = [Keypad::A; 5];
    let mut number = 0;
    for (i, &b) in input.as_bytes().iter().enumerate() {
        code[i] = Keypad::from(b);
        if b.is_ascii_digit() {
            number = number * 10 + (b - b'0') as usize;
        }
    }
    (code, number)
}

fn main() {
    let input = input_str!(2024, 21);

    let codes = parse(&input);

    let part1 = bench("Part 1", || solve::<2>(&codes));
    println!("Part 1: {}", part1);

    let part2 = bench("Part 2", || solve::<25>(&codes));
    println!("Part 2: {}", part2);
}
