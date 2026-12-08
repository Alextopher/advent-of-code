use std::collections::{HashMap, HashSet};

use aoc::{bench, input_str};

type Edges = HashMap<i32, Vec<i32>>;

fn parse(input: &str) -> (Edges, Vec<i32>) {
    let mut edges: Edges = HashMap::new();
    let mut corners = HashSet::new();

    for (a, b) in input
        .lines()
        .map(|line| line.split(['-', ',']))
        .map(|mut parts| std::iter::repeat(parts.next().unwrap()).zip(parts))
        .flatten()
        .map(|(a, b)| (a.parse::<i32>().unwrap(), b.parse::<i32>().unwrap()))
    {
        for (node, other) in [(a, b), (b, a)] {
            let neighbors = edges.entry(node).or_default();
            neighbors.push(other);

            // a corner has exactly 2 edges: it becomes one at degree 2 and stops at degree 3
            match neighbors.len() {
                2 => {
                    corners.insert(node);
                }
                3 => {
                    corners.remove(&node);
                }
                _ => {}
            }
        }
    }

    (edges, corners.into_iter().collect())
}

fn part1(edges: &Edges, corners: &[i32]) -> i32 {
    let mut layer = corners.to_vec();
    let mut next = Vec::new();

    // nodes are marked visited when enqueued, so each node lands in exactly
    // one layer and never appears twice within one
    let mut visited: HashSet<i32> = layer.iter().copied().collect();

    while layer.len() > 1 {
        next.clear();

        for node in &layer {
            if let Some(neighbors) = edges.get(node) {
                for &neighbor in neighbors {
                    if visited.insert(neighbor) {
                        next.push(neighbor);
                    }
                }
            }
        }

        std::mem::swap(&mut layer, &mut next);
    }

    layer[0]
}

fn part2(edges: &Edges, corners: &[i32]) -> (i32, i32) {
    // the graph is a side x side grid
    let side = (edges.len() as f64).sqrt() as i32;

    // find adjacent corners
    let a = corners[0];
    let from_a = distances_from(edges, a);
    let b = *corners.iter().find(|c| from_a[c] == side - 1).unwrap();
    let from_b = distances_from(edges, b);

    // Local coordinates can be computed from its distances to two adjacent corners:
    // with A = (0, 0) and B = (side - 1, 0): dA = x + y and dB = (side - 1 - x) + y.
    let local = |node: i32| {
        let y = (from_a[&node] + from_b[&node] - (side - 1)) / 2;
        (from_a[&node] - y, y)
    };

    // The local frame may be rotated/mirrored and shifted relative to the real map. Find the
    // one of the 8 orientations (plus a shift) that puts nodes 1, 2 and 3 on their given spots.
    for swap in [false, true] {
        for (sx, sy) in [(1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let orient = |node: i32| {
                let (x, y) = local(node);
                let (x, y) = if swap { (y, x) } else { (x, y) };
                (x * sx, y * sy)
            };

            let (o1x, o1y) = orient(1);
            let (o2x, o2y) = orient(2);
            let (o3x, o3y) = orient(3);

            let shift1 = (47 - o1x, 30 - o1y);
            let shift2 = (29 - o2x, 59 - o2y);
            let shift3 = (56 - o3x, 35 - o3y);

            if shift1 == shift2 && shift2 == shift3 {
                let (x, y) = orient(2026);
                return (x + shift1.0, y + shift1.1);
            }
        }
    }

    unreachable!("no orientation fits");
}

/// Graph distance (BFS layer count) from `start` to every reachable node.
fn distances_from(edges: &Edges, start: i32) -> HashMap<i32, i32> {
    let mut layer = vec![start];
    let mut next = Vec::new();
    let mut distances = HashMap::from([(start, 0)]);
    let mut depth = 0;

    while !layer.is_empty() {
        next.clear();
        depth += 1;

        for node in &layer {
            if let Some(neighbors) = edges.get(node) {
                for &neighbor in neighbors {
                    if !distances.contains_key(&neighbor) {
                        distances.insert(neighbor, depth);
                        next.push(neighbor);
                    }
                }
            }
        }

        std::mem::swap(&mut layer, &mut next);
    }

    distances
}

fn main() {
    let input = input_str!(2026, 6);

    let (edges, corners) = bench("Parse", || parse(input));

    let p1 = bench("Part 1", || part1(&edges, &corners));
    println!("Part 1: {p1}");

    let p2 = bench("Part 2", || part2(&edges, &corners));
    println!("Part 2: {},{}", p2.0, p2.1);
}
