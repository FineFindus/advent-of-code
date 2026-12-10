use std::collections::{BinaryHeap, HashMap, HashSet};

fn find_path(
    grid: &[&[u8]],
    start: (isize, isize),
    goal: (isize, isize),
) -> Option<Vec<(isize, isize)>> {
    let mut queue = BinaryHeap::from([start]);
    let mut visited = HashSet::from([start]);
    let mut parents = HashMap::new();

    while let Some(node) = queue.pop() {
        if node == goal {
            let mut path = vec![goal];

            let mut current = goal;
            while let Some(&parent) = parents.get(&current) {
                path.push(parent);
                current = parent;
            }
            path.reverse();

            return Some(path);
        }

        let mut direction = (0, 1);
        for _ in 0..4 {
            direction = (direction.1, -direction.0);
            let position = (node.0 + direction.0, node.1 + direction.1);
            let candidate = position;

            if grid[position.0 as usize][position.1 as usize] == b'#' || !visited.insert(position) {
                continue;
            }

            queue.push(candidate);
            parents.insert(position, node);
        }
    }

    None
}

pub fn part_one(input: &str) -> Option<usize> {
    let grids = input
        .split("\n\n")
        .map(|grid| grid.lines().map(|line| line.as_bytes()).collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut product = 1;
    for grid in grids {
        let robots = grid[1]
            .iter()
            .enumerate()
            .filter_map(|(index, char)| if char == &b'@' { Some(index) } else { None });

        let height = grid.len();
        let targets = grid[height - 2]
            .iter()
            .enumerate()
            .filter_map(|(index, char)| if char == &b'S' { Some(index) } else { None });

        let mut sum = 0;
        for (robot, shelter) in robots.zip(targets) {
            sum += find_path(
                &grid,
                (1, robot as isize),
                (height as isize - 2, shelter as isize),
            )
            .unwrap()
            .len()
                - 1;
        }
        product *= sum;
    }

    Some(product)
}

pub fn part_two(_input: &str) -> Option<u32> {
    None
}

fn main() {
    const INPUT: &str = include_str!("../data/inputs/10.txt");

    advent_of_code::solve(part_one, INPUT, 1);
    advent_of_code::solve(part_two, INPUT, 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../data/examples/10.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), Some(48384));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), None);
    }
}
