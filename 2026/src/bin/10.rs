use std::{
    cmp::{Ordering, Reverse},
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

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

fn find_path_multiple(
    grid: &[&[u8]],
    start_positions: Vec<(isize, isize)>,
    goal: Vec<(isize, isize)>,
) -> Option<Vec<Vec<(isize, isize)>>> {
    let mut parents: HashMap<Vec<(isize, isize)>, Option<Vec<(isize, isize)>>> = HashMap::new();
    parents.insert(start_positions.clone(), None);

    let mut queue = VecDeque::from([start_positions]);

    while let Some(node) = queue.pop_front() {
        if node == goal {
            let mut path = Vec::new();
            let mut current = node;
            while let Some(Some(parent)) = parents.remove(&current) {
                path.push(parent.clone());
                current = parent;
            }

            return Some(path);
        }

        let mut direction = (0, 1);
        for _ in 0..4 {
            direction = (direction.1, -direction.0);
            let mut next_node = Vec::with_capacity(node.len());
            for (node_position, goal) in node.iter().zip(goal.iter()) {
                let position = (node_position.0 + direction.0, node_position.1 + direction.1);
                let candidate = position;

                let next_position = if grid[position.0 as usize][position.1 as usize] == b'#' {
                    *node_position
                } else {
                    candidate
                };

                next_node.push(next_position);
            }

            if !parents.contains_key(&next_node) {
                parents.insert(next_node.clone(), Some(node.clone()));
                queue.push_back(next_node);
            }
        }
    }

    None
}

pub fn part_two(input: &str) -> Option<usize> {
    let grids = input
        .split("\n\n")
        .map(|grid| grid.lines().map(|line| line.as_bytes()).collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let mut product = 1;
    for grid in grids {
        let robots = grid[1]
            .iter()
            .enumerate()
            .filter_map(|(index, char)| if char == &b'@' { Some(index) } else { None })
            .map(|index| (1, index as isize))
            .collect::<Vec<_>>();

        let height = grid.len();
        let targets = grid[height - 2]
            .iter()
            .enumerate()
            .filter_map(|(index, char)| if char == &b'S' { Some(index) } else { None })
            .map(|index| (height as isize - 2, index as isize))
            .collect::<Vec<_>>();

        product *= find_path_multiple(&grid, robots, targets).unwrap().len();
    }

    Some(product)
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
        assert_eq!(part_two(EXAMPLE), Some(11424));
    }
}
