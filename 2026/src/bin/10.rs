use std::{
    cmp::Ordering,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

fn find_path(grid: &[&[u8]], start: (isize, isize), goal: (isize, isize)) -> Option<usize> {
    let mut queue = BinaryHeap::from([(start, 0)]);
    let mut visited = HashSet::from([start]);

    while let Some((node, steps)) = queue.pop() {
        if node == goal {
            return Some(steps);
        }

        let mut direction = (0, 1);
        for _ in 0..4 {
            direction = (direction.1, -direction.0);
            let position = (node.0 + direction.0, node.1 + direction.1);
            let candidate = position;

            if grid[position.0 as usize][position.1 as usize] == b'#' || !visited.insert(position) {
                continue;
            }

            queue.push((candidate, steps + 1));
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
            .unwrap();
        }
        product *= sum;
    }

    Some(product)
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Node {
    positions: Vec<(isize, isize)>,
    steps: u16,
    cost: u16,
}

impl Ord for Node {
    fn cmp(&self, other: &Self) -> Ordering {
        (other.cost + other.steps).cmp(&(self.cost + self.steps))
    }
}

impl PartialOrd for Node {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn find_path_multiple(
    grid: &[&[u8]],
    start_positions: Vec<(isize, isize)>,
    goal: Vec<(isize, isize)>,
    heuristics: &[u16],
) -> Option<usize> {
    let mut costs = HashMap::from([(start_positions.clone(), 0)]);

    let start_node = Node {
        positions: start_positions,
        steps: 0,
        cost: 0,
    };
    let mut queue = BinaryHeap::from([start_node]);

    while let Some(node) = queue.pop() {
        if node.steps > costs[&node.positions] {
            continue;
        }

        if node.positions == goal {
            return Some(node.steps as usize);
        }

        let mut direction = (0, 1);
        for _ in 0..4 {
            direction = (direction.1, -direction.0);

            let mut next_positions = Vec::with_capacity(node.positions.len());
            let mut cost = 0;
            for node_position in &node.positions {
                let position = (node_position.0 + direction.0, node_position.1 + direction.1);

                let next_position = if grid[position.0 as usize][position.1 as usize] == b'#' {
                    *node_position
                } else {
                    position
                };

                cost = cost.max(
                    heuristics[next_position.0 as usize * grid[0].len() + next_position.1 as usize],
                );
                next_positions.push(next_position);
            }

            if next_positions == node.positions {
                continue;
            }

            let steps = node.steps + 1;
            if costs
                .get(&next_positions)
                .is_none_or(|&existing_steps| steps < existing_steps)
            {
                costs.insert(next_positions.clone(), steps);
                queue.push(Node {
                    positions: next_positions,
                    cost,
                    steps,
                });
            }
        }
    }

    None
}

fn compute_heuristics(grid: &[&[u8]], start: (isize, isize), heuristics: &mut [u16]) {
    let mut queue = VecDeque::from([(start, 0)]);
    heuristics[start.0 as usize * grid[0].len() + start.1 as usize] = 0;

    while let Some((node, steps)) = queue.pop_front() {
        let mut direction = (0, 1);
        for _ in 0..4 {
            direction = (direction.1, -direction.0);
            let position = (node.0 + direction.0, node.1 + direction.1);
            let candidate = position;

            if heuristics[position.0 as usize * grid[0].len() + position.1 as usize] != u16::MAX {
                continue;
            }

            if grid[position.0 as usize][position.1 as usize] == b'#' {
                continue;
            }

            heuristics[position.0 as usize * grid[0].len() + position.1 as usize] = steps + 1;
            queue.push_back((candidate, steps + 1));
        }
    }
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

        let mut heuristics = vec![u16::MAX; grid[0].len() * grid.len()];
        for goal in &targets {
            compute_heuristics(&grid, *goal, &mut heuristics);
        }
        product *= find_path_multiple(&grid, robots, targets, &heuristics).unwrap();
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
