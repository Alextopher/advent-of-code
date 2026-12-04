use aoc::{bench, input_str};

// uses the shoelace theorem to calculate the area of a polygon
// including the perimeter points
//
// takes the polygon's vertices in order
fn shoelace(iter: impl Iterator<Item = (i64, i64)>) -> i64 {
    let mut iter = iter;
    let Some(first) = iter.next() else {
        return 0;
    };

    let (mut area2, mut perimeter) = (0i64, 0i64);
    let mut prev = first;
    for p in iter.chain(std::iter::once(first)) {
        area2 += prev.0 * p.1 - prev.1 * p.0;
        perimeter += (p.0 - prev.0).abs() + (p.1 - prev.1).abs();
        prev = p;
    }

    // Pick's theorem: interior = A - b/2 + 1, so interior + b = A + b/2 + 1
    (area2.abs() + perimeter) / 2 + 1
}

// turns a sequence of relative moves into vertices
fn vertices(moves: impl Iterator<Item = (i64, i64)>) -> impl Iterator<Item = (i64, i64)> {
    moves.scan((0i64, 0i64), |pos, (dx, dy)| {
        pos.0 += dx;
        pos.1 += dy;
        Some(*pos)
    })
}

fn part1(input: &str) -> i64 {
    let moves = input.lines().map(|line| {
        // R 6 (#70c710)
        let parts: Vec<&str> = line.split_whitespace().collect();
        let dist = parts[1].parse::<i64>().unwrap();
        match parts[0] {
            "R" => (dist, 0),
            "L" => (-dist, 0),
            "U" => (0, -dist),
            "D" => (0, dist),
            _ => unreachable!(),
        }
    });

    shoelace(vertices(moves))
}

fn part2(input: &[u8]) -> i64 {
    let moves = input
        .split(|&c| c == b'\n')
        .filter(|line| !line.is_empty())
        .map(|line| {
            // R 6 (#70c710)
            let dir = line.get(line.len() - 2).unwrap();
            let dist =
                i64::from_ascii_bytes_radix(&line[line.len() - 7..line.len() - 2], 16).unwrap();
            match dir {
                b'0' => (dist, 0),
                b'1' => (0, dist),
                b'2' => (-dist, 0),
                b'3' => (0, -dist),
                _ => unreachable!(),
            }
        });

    shoelace(vertices(moves))
}

fn main() {
    let input = input_str!(2023, 18);

    let p1 = bench("Part 1", || part1(input));
    println!("Part 1: {p1}");
    let p2 = bench("Part 2", || part2(input.as_bytes()));
    println!("Part 2: {p2}");
}

#[test]
fn test_example() {
    let input = "R 6 (#70c710)\nD 5 (#0dc571)\nL 2 (#5713f0)\nD 2 (#d2c081)\nR 2 (#59c680)\nD 2 (#411b91)\nL 5 (#8ceee2)\nU 2 (#caa173)\nL 1 (#1b58a2)\nU 2 (#caa171)\nR 2 (#7807d2)\nU 3 (#a77fa3)\nL 2 (#015232)\nU 2 (#7a21e3)";
    assert_eq!(part1(input), 62);
    assert_eq!(part2(input.as_bytes()), 952408144115);
}
