use std::cell::RefCell;

use aoc::{bench, input_str, Node, Tree};
use itertools::Itertools;

type FileSystem = Tree<RefCell<(String, Option<usize>)>>;

fn parse(content: &str) -> FileSystem {
    let mut lines = aoc::get_lines(content).peekable();

    let file_system: FileSystem = Tree::new(RefCell::new((String::from("/"), None)));
    let mut current_node = file_system.root();

    while let Some(line) = lines.next() {
        let split = line.split_whitespace().collect_vec();

        // Either "$ cd path" or "$ ls"
        if split[1] == "cd" {
            let path = split[2];

            if path == ".." {
                current_node = current_node.parent().unwrap();
            } else if path == "/" {
                current_node = file_system.root();
            } else {
                current_node = current_node
                    .children()
                    .into_iter()
                    .find(|n| (*n).borrow().0 == path)
                    .unwrap();
            }
        } else if split[1] == "ls" {
            // next few lines are "dir name" or "size name"
            while let Some(line) = lines.peek() {
                let split = line.split_whitespace().collect_vec();
                // If the next line is a command we're done processing this ls
                if split[0] == "$" {
                    break;
                }

                let name = split[1];
                if split[0] == "dir" {
                    current_node.add_child(RefCell::new((name.to_string(), None)));
                } else {
                    let size = split[0].parse::<usize>().unwrap();
                    let mut inner = current_node.borrow_mut();

                    match inner.1 {
                        Some(ref mut s) => *s += size,
                        None => inner.1 = Some(size),
                    }
                }

                lines.next();
            }
        } else {
            panic!("Unknown command: {}", split[1]);
        }
    }

    update_sizes(&mut file_system.root());

    file_system
}

fn part1(file_system: &FileSystem) -> usize {
    // sum the sizes of directories < 100000
    file_system
        .iter_preorder()
        .filter_map(|n| {
            let size = n.borrow().1.unwrap();
            (size < 100000).then_some(size)
        })
        .sum::<usize>()
}

fn part2(file_system: &FileSystem) -> usize {
    let max_size = 70000000;
    let remaining = max_size - file_system.root().borrow().1.unwrap();

    // find the smallest file such that total size - file_system > 30000000
    file_system
        .iter_preorder()
        .map(|n| n.borrow().1.unwrap())
        .filter(|size| remaining + size > 30000000)
        .min()
        .unwrap()
}

/// Update the sizes of all the directories to include the sizes of their children
/// + their own size
fn update_sizes(node: &mut Node<RefCell<(String, Option<usize>)>>) {
    let mut size = 0;

    for mut child in node.children() {
        update_sizes(&mut child);
        size += child.borrow().1.unwrap();
    }

    let mut inner = node.borrow_mut();
    match inner.1 {
        Some(ref mut s) => *s += size,
        None => inner.1 = Some(size),
    }
}

fn main() {
    let input = input_str!(2022, 7);
    let file_system = bench("Parse", || parse(input));
    let p1 = bench("Part 1", || part1(&file_system));
    println!("Part 1: {p1}");
    let p2 = bench("Part 2", || part2(&file_system));
    println!("Part 2: {p2}");
}

#[test]
fn part1_example() {
    assert_eq!(part1(&parse(include_str!("../example.txt"))), 95437);
}

#[test]
fn part2_example() {
    assert_eq!(part2(&parse(include_str!("../example.txt"))), 24933642);
}
