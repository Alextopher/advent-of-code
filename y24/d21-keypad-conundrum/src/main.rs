use std::collections::{HashMap, VecDeque};

use aoc::{bench, input_str};
use rustc_hash::FxHashSet;
use smallvec::{Array, SmallVec};

// +---+---+---+
// | 7 | 8 | 9 |
// +---+---+---+
// | 4 | 5 | 6 |
// +---+---+---+
// | 1 | 2 | 3 |
// +---+---+---+
//     | 0 | A |
//     +---+---+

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

impl From<char> for Keypad {
    fn from(c: char) -> Self {
        match c {
            '0' => Self::Zero,
            '1' => Self::One,
            '2' => Self::Two,
            '3' => Self::Three,
            '4' => Self::Four,
            '5' => Self::Five,
            '6' => Self::Six,
            '7' => Self::Seven,
            '8' => Self::Eight,
            '9' => Self::Nine,
            'A' => Self::A,
            _ => unreachable!(),
        }
    }
}

impl From<Keypad> for char {
    fn from(k: Keypad) -> Self {
        match k {
            Keypad::Zero => '0',
            Keypad::One => '1',
            Keypad::Two => '2',
            Keypad::Three => '3',
            Keypad::Four => '4',
            Keypad::Five => '5',
            Keypad::Six => '6',
            Keypad::Seven => '7',
            Keypad::Eight => '8',
            Keypad::Nine => '9',
            Keypad::A => 'A',
        }
    }
}

// Paths of directional presses, sized for the longest path on each pad:
type Path = SmallVec<[Directional; 6]>;

// paths_between returns the directional presses (each ending in A) needed to
// move an arm from position `from` to `to` and press it.
fn paths_between<A: Array<Item = Directional>>(
    from: (i8, i8),
    to: (i8, i8),
    gap: (i8, i8),
) -> SmallVec<[SmallVec<A>; 2]> {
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
    let dr = (r2 - r1).unsigned_abs() as usize;
    let dc = (c2 - c1).unsigned_abs() as usize;

    let build = |first: (Directional, usize), second: (Directional, usize)| {
        let mut path = SmallVec::<A>::new();
        path.extend(std::iter::repeat_n(first.0, first.1));
        path.extend(std::iter::repeat_n(second.0, second.1));
        path.push(Directional::A);
        path
    };

    let mut paths = SmallVec::new();

    // horizontal first: the corner is (r1, c2)
    if (r1, c2) != gap {
        paths.push(build((horizontal, dc), (vertical, dr)));
    }

    // vertical first: the corner is (r2, c1). If either leg is empty this is
    // the same path as above, so skip it.
    if (r2, c1) != gap && dr != 0 && dc != 0 {
        paths.push(build((vertical, dr), (horizontal, dc)));
    }

    paths
}

impl Keypad {
    fn new() -> Self {
        Self::A
    }

    // (row, col) with the top-left of the pad as the origin. The gap is at (3, 0).
    fn position(self) -> (i8, i8) {
        match self {
            Self::Seven => (0, 0),
            Self::Eight => (0, 1),
            Self::Nine => (0, 2),
            Self::Four => (1, 0),
            Self::Five => (1, 1),
            Self::Six => (1, 2),
            Self::One => (2, 0),
            Self::Two => (2, 1),
            Self::Three => (2, 2),
            Self::Zero => (3, 1),
            Self::A => (3, 2),
        }
    }

    // candidate_paths returns the directional presses (each ending in A) needed
    // to move from self to `to` and press it.
    fn candidate_paths(self, to: Self) -> SmallVec<[Path; 2]> {
        paths_between(self.position(), to.position(), (3, 0))
    }

    fn up(self) -> Option<Self> {
        match self {
            Self::Zero => Some(Self::Two),
            Self::Two => Some(Self::Five),
            Self::Five => Some(Self::Eight),

            Self::A => Some(Self::Three),
            Self::Three => Some(Self::Six),
            Self::Six => Some(Self::Nine),

            Self::One => Some(Self::Four),
            Self::Four => Some(Self::Seven),

            _ => None,
        }
    }

    fn down(self) -> Option<Self> {
        match self {
            Self::Nine => Some(Self::Six),
            Self::Six => Some(Self::Three),
            Self::Three => Some(Self::A),

            Self::Eight => Some(Self::Five),
            Self::Five => Some(Self::Two),
            Self::Two => Some(Self::Zero),

            Self::Seven => Some(Self::Four),
            Self::Four => Some(Self::One),

            _ => None,
        }
    }

    fn right(self) -> Option<Self> {
        match self {
            Self::Zero => Some(Self::A),

            Self::One => Some(Self::Two),
            Self::Two => Some(Self::Three),

            Self::Four => Some(Self::Five),
            Self::Five => Some(Self::Six),

            Self::Seven => Some(Self::Eight),
            Self::Eight => Some(Self::Nine),

            _ => None,
        }
    }

    fn left(self) -> Option<Self> {
        match self {
            Self::Nine => Some(Self::Eight),
            Self::Eight => Some(Self::Seven),

            Self::Six => Some(Self::Five),
            Self::Five => Some(Self::Four),

            Self::Three => Some(Self::Two),
            Self::Two => Some(Self::One),

            Self::A => Some(Self::Zero),

            _ => None,
        }
    }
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

impl From<char> for Directional {
    fn from(c: char) -> Self {
        match c {
            'A' => Self::A,
            '^' => Self::Up,
            'v' => Self::Down,
            '<' => Self::Left,
            '>' => Self::Right,
            _ => unreachable!(),
        }
    }
}

impl Directional {
    fn new() -> Self {
        Self::A
    }

    // (row, col) with the top-left of the pad as the origin. The gap is at (0, 0).
    fn position(self) -> (i8, i8) {
        match self {
            Self::Up => (0, 1),
            Self::A => (0, 2),
            Self::Left => (1, 0),
            Self::Down => (1, 1),
            Self::Right => (1, 2),
        }
    }

    // candidate_paths returns the directional presses (each ending in A) needed
    // to move from self to `to` and press it.
    fn candidate_paths(self, to: Self) -> SmallVec<[Path; 2]> {
        paths_between(self.position(), to.position(), (0, 0))
    }

    fn up(self) -> Option<Self> {
        match self {
            Self::Right => Some(Self::A),
            Self::Down => Some(Self::Up),
            _ => None,
        }
    }

    fn down(self) -> Option<Self> {
        match self {
            Self::A => Some(Self::Right),
            Self::Up => Some(Self::Down),
            _ => None,
        }
    }

    fn left(self) -> Option<Self> {
        match self {
            Self::Right => Some(Self::Down),
            Self::Down => Some(Self::Left),

            Self::A => Some(Self::Up),
            _ => None,
        }
    }

    fn right(self) -> Option<Self> {
        match self {
            Self::Left => Some(Self::Down),
            Self::Down => Some(Self::Right),

            Self::Up => Some(Self::A),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct State<const N: usize> {
    results: [Option<Keypad>; 5],
    // directionals[0] is the pad the human types on, directionals[i] controls
    // directionals[i + 1], and the last one controls the numeric keypad.
    directionals: [Directional; N],
    numeric: Keypad,
}

impl<const N: usize> State<N> {
    fn new() -> Self {
        Self {
            results: [None; 5],
            directionals: [Directional::new(); N],
            numeric: Keypad::new(),
        }
    }

    // move_first applies a move to directionals[0] (the human's arm)
    fn move_first(self, f: fn(Directional) -> Option<Directional>) -> Option<Self> {
        f(self.directionals[0]).map(|d| {
            let mut directionals = self.directionals;
            directionals[0] = d;
            Self {
                directionals,
                ..self
            }
        })
    }

    fn execute(self, c: Directional) -> Option<Self> {
        match c {
            Directional::Up => self.up(),
            Directional::Down => self.down(),
            Directional::Left => self.left(),
            Directional::Right => self.right(),
            Directional::A => self.activate(),
        }
    }

    fn left(self) -> Option<Self> {
        // see if directionals[0] can be moved left
        self.move_first(Directional::left)
    }

    fn right(self) -> Option<Self> {
        // see if directionals[0] can be moved right
        self.move_first(Directional::right)
    }

    fn up(self) -> Option<Self> {
        // see if directionals[0] can be moved up
        self.move_first(Directional::up)
    }

    fn down(self) -> Option<Self> {
        // see if directionals[0] can be moved down
        self.move_first(Directional::down)
    }

    // push_result records a keypad press in the first free slot of results.
    // Returns None if results is already full.
    fn push_result(mut self, k: Keypad) -> Option<Self> {
        let slot = self.results.iter_mut().find(|r| r.is_none())?;
        *slot = Some(k);
        Some(self)
    }

    // activate pushes the A button possibly causing a cascade. If the numeric
    // keypad is activated the key is pushed onto results.
    //
    // None means the cascade moved an arm off its keypad (invalid) or results
    // overflowed.
    fn activate(self) -> Option<Self> {
        // The press cascades through every directional pad whose arm is on A.
        // The first arm (index i) not on A is the one whose button is finally
        // pressed, and it moves the next arm in the chain (or the numeric arm
        // if it is the last directional).
        let Some(i) = self.directionals.iter().position(|&d| d != Directional::A) else {
            // every directional arm is on A, so the numeric key is pressed
            return self.push_result(self.numeric);
        };

        let pressed = self.directionals[i];

        if i + 1 < N {
            // move directionals[i + 1] using a direction pressed on directionals[i]'s pad
            let f: fn(Directional) -> Option<Directional> = match pressed {
                Directional::Up => Directional::up,
                Directional::Down => Directional::down,
                Directional::Left => Directional::left,
                Directional::Right => Directional::right,
                Directional::A => unreachable!(),
            };
            f(self.directionals[i + 1]).map(|d| {
                let mut directionals = self.directionals;
                directionals[i + 1] = d;
                Self {
                    directionals,
                    ..self
                }
            })
        } else {
            // move the numeric arm using a direction pressed on the last directional pad
            let f: fn(Keypad) -> Option<Keypad> = match pressed {
                Directional::Up => Keypad::up,
                Directional::Down => Keypad::down,
                Directional::Left => Keypad::left,
                Directional::Right => Keypad::right,
                Directional::A => unreachable!(),
            };
            f(self.numeric).map(|n| Self { numeric: n, ..self })
        }
    }
}

const ACTIONS: &[Directional] = &[
    Directional::Up,
    Directional::Down,
    Directional::Left,
    Directional::Right,
    Directional::A,
];

// compare if 2 Option<Keypad> arrays are 'consistent'
// meaning that every where b has a Some value, a must have a matching Some value at the same index
fn is_consistent(a: &[Option<Keypad>], b: &[Option<Keypad>]) -> bool {
    for (a, b) in a.iter().zip(b.iter()) {
        if let (Some(a), Some(b)) = (a, b) {
            if a != b {
                return false;
            }
        }
    }
    true
}

fn inner<const N: usize>(code: [Option<Keypad>; 5]) -> usize {
    let mut visited = FxHashSet::default();
    let mut queue = VecDeque::new();

    queue.push_back((State::<N>::new(), 0));
    while let Some((state, depth)) = queue.pop_front() {
        if !visited.insert(state) {
            continue;
        }

        if state.results == code {
            return depth;
        }

        let next = ACTIONS
            .into_iter()
            .copied()
            .flat_map(|d| state.execute(d))
            .filter(|state| is_consistent(&code, &state.results))
            .map(|state| (state, depth + 1));

        queue.extend(next);
    }

    todo!()
}

fn part1(input: &str) -> usize {
    let mut acc = 0;
    for line in input.lines() {
        let (code, number) = parse_code(line);
        let length = inner::<2>(code);
        acc += length * number;
    }
    acc
}

fn cost(cache: &mut HashMap<(Path, usize), usize>, path: Path, depth: usize) -> usize {
    if depth == 0 {
        return 1;
    }

    if let Some(&c) = cache.get(&(path.clone(), depth)) {
        return c;
    }

    let mut acc = 0;
    let mut prev = Directional::A;
    for key in &path {
        let paths = prev.candidate_paths(*key);

        let min_cost = paths
            .iter()
            .map(|p| cost(cache, p.clone(), depth - 1))
            .min()
            .unwrap();

        acc += min_cost;
        prev = *key;
    }

    cache.insert((path, depth), acc);
    acc
}

fn number_cost(
    cache: &mut HashMap<(Path, usize), usize>,
    code: [Option<Keypad>; 5],
    depth: usize,
) -> usize {
    let mut acc = 0;
    let mut prev = Keypad::A;
    for key in code.iter().flatten() {
        let paths = prev.candidate_paths(*key);
        let min_cost = paths
            .iter()
            .map(|p| cost(cache, p.clone(), depth - 1))
            .min()
            .unwrap();
        acc += min_cost;
        prev = *key;
    }
    acc
}

fn part2(input: &str) -> usize {
    let mut acc = 0;
    let mut cache = HashMap::new();
    for line in input.lines() {
        let (code, number) = parse_code(line);
        let length = number_cost(&mut cache, code, 2 + 25);
        acc += length * number;
    }
    acc
}

// 029A
fn parse_code(input: &str) -> ([Option<Keypad>; 5], usize) {
    let mut code = [None; 5];
    let mut number = 0;
    for (i, c) in input.chars().enumerate() {
        code[i] = Some(Keypad::from(c));
        if let Some(digit) = c.to_digit(10) {
            number = number * 10 + digit as usize;
        }
    }
    (code, number)
}

fn main() {
    let input = input_str!(2024, 21);

    let part1 = bench("part1", || part1(&input));
    println!("Part 1: {}", part1);
    let part2 = bench("part2", || part2(&input));
    println!("Part 2: {}", part2);
}

#[test]
fn test_execute() {
    let pairs = [
        (
            "029A",
            "<vA<AA>>^AvAA<^A>A<v<A>>^AvA^A<vA>^A<v<A>^A>AAvA^A<v<A>A>^AAAvA<^A>A",
        ),
        (
            "980A",
            "<v<A>>^AAAvA^A<vA<AA>>^AvAA<^A>A<v<A>A>^AAAvA<^A>A<vA>^A<A>A",
        ),
        (
            "179A",
            "<v<A>>^A<vA<A>>^AAvAA<^A>A<v<A>>^AAvA^A<vA>^AA<A>A<v<A>A>^AAAvA<^A>A",
        ),
        (
            "456A",
            "<v<A>>^AA<vA<A>>^AAvAA<^A>A<vA>^A<A>A<vA>^A<A>A<v<A>A>^AAvA<^A>A",
        ),
        (
            "379A",
            "<v<A>>^AvA^A<vA<AA>>^AAvA<^A>AAvA^A<vA>^AA<A>A<v<A>A>^AAAvA<^A>A",
        ),
    ];

    for (code, instructions) in pairs {
        let mut state = State::<2>::new();

        for c in instructions.chars() {
            state = state
                .execute(Directional::from(c))
                .unwrap_or_else(|| panic!("unreachable state in example {}", code));
        }

        let results: Vec<Keypad> = state.results.iter().flatten().copied().collect();

        // convert code to Vec<Keypad>
        let code: Vec<Keypad> = code.chars().map(|c| Keypad::from(c)).collect();

        // assert the codes are equal
        assert_eq!(results, code);
    }
}
