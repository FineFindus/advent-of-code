use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
enum Direction {
    Up = 0,
    Right = 1,
    Down = 2,
    Left = 3,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    fn delta(&self) -> (isize, isize) {
        match self {
            Direction::Up => (-1, 0),
            Direction::Down => (1, 0),
            Direction::Left => (0, -1),
            Direction::Right => (0, 1),
        }
    }

    fn inverse(&self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

#[derive(Debug, Clone)]
struct Room {
    id: char,
    recursive_layout: Vec<Vec<u8>>,
    cost: Vec<[[Option<u64>; 4]; 4]>,
}

impl Room {
    fn new(id: char, recursive_layout: Vec<Vec<u8>>, mundane_layout: Vec<Vec<u8>>) -> Self {
        Self {
            id,
            recursive_layout,
            cost: vec![Self::compute_cost(&mundane_layout)],
        }
    }

    fn cost(&self, level: usize, entry: Direction, exit: Direction) -> Option<u64> {
        self.cost.get(level)?[entry as usize][exit as usize]
    }

    fn compute_cost(grid: &[Vec<u8>]) -> [[Option<u64>; 4]; 4] {
        let height = grid.len();
        let width = grid[0].len();

        let doors = [
            (0, width / 2),
            (height / 2, width - 1),
            (height - 1, width / 2),
            (height / 2, 0),
        ];

        let mut cost = [[None; 4]; 4];
        for (entry_index, start) in doors.into_iter().enumerate() {
            debug_assert!(grid[start.0][start.1] == b'.');

            let mut distances = vec![vec![u64::MAX; width]; height];
            let mut queue = VecDeque::new();
            distances[start.0][start.1] = 0;
            queue.push_back(start);

            while let Some((row, col)) = queue.pop_front() {
                let distance = distances[row][col];

                for delta in [(-1, 0), (1, 0), (0, -1), (0, 1)] {
                    let next_row = row as isize + delta.0;
                    let next_col = col as isize + delta.1;
                    if next_row < 0
                        || next_col < 0
                        || next_row as usize >= height
                        || next_col as usize >= width
                    {
                        continue;
                    }

                    let (next_row, next_col) = (next_row as usize, next_col as usize);
                    if grid[next_row][next_col] == b'#' || distances[next_row][next_col] != u64::MAX
                    {
                        continue;
                    }

                    distances[next_row][next_col] = distance + 1;
                    queue.push_back((next_row, next_col));
                }
            }

            for (exit_index, &(target_row, target_col)) in doors.iter().enumerate() {
                let d = distances[target_row][target_col];
                if d != u64::MAX {
                    cost[entry_index][exit_index] = Some(d);
                }
            }
        }

        cost
    }

    fn simplify(
        &self,
        level: usize,
        entry: Direction,
        rooms: &HashMap<char, Room>,
    ) -> [Option<u64>; 4] {
        let height = self.recursive_layout.len() as isize;
        let width = self.recursive_layout[0].len() as isize;

        let doors = [
            (0, width / 2),
            (height / 2, width - 1),
            (height - 1, width / 2),
            (height / 2, 0),
        ];

        let mut queue = BinaryHeap::new();
        queue.push(Reverse((0, doors[entry as usize], entry)));
        let mut visited = HashSet::new();

        let mut exit_cost = [None; 4];

        while let Some(Reverse((cost, node, incoming_direction))) = queue.pop() {
            if !visited.insert((node, incoming_direction)) {
                continue;
            }

            let (row, col) = node;
            if row < 0 || col < 0 || row >= height || col >= width {
                exit_cost[incoming_direction.inverse() as usize].get_or_insert(cost);
                continue;
            }

            let room = &rooms[&(self.recursive_layout[row as usize][col as usize] as char)];
            for exit in Direction::ALL {
                let Some(exit_cost) = room.cost(level - 1, incoming_direction, exit) else {
                    continue;
                };

                let delta = exit.delta();
                let next = (row + delta.0, col + delta.1);
                let outside = next.0 < 0 || next.1 < 0 || next.0 >= height || next.1 >= width;

                queue.push(Reverse((
                    cost + exit_cost + !outside as u64,
                    next,
                    exit.inverse(),
                )));
            }
        }

        exit_cost
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut rooms = input
        .split("\n\n\n")
        .map(|room| room.split("\n\n"))
        .map(|mut split| {
            Room::new(
                split.next().unwrap().as_bytes()[6] as char,
                split
                    .next()
                    .unwrap()
                    .lines()
                    .map(|line| line.as_bytes().to_vec())
                    .collect::<Vec<_>>(),
                split
                    .next()
                    .unwrap()
                    .lines()
                    .map(|line| line.as_bytes().to_vec())
                    .collect::<Vec<_>>(),
            )
        })
        .map(|room| (room.id, room))
        .collect::<HashMap<_, _>>();

    let keys = rooms.clone();
    for level in 1..=9 {
        for entry in Direction::ALL {
            for id in keys.keys() {
                let costs = rooms[id].simplify(level, entry, &rooms);

                let room = rooms.get_mut(id).unwrap();

                if room.cost.len() <= level {
                    room.cost.push([[None; 4]; 4]);
                }

                room.cost[level][entry as usize] = costs;
            }
        }
    }

    rooms
        .get(&'T')
        .unwrap()
        .cost(9, Direction::Left, Direction::Right)
}

fn main() {
    const INPUT: &str = include_str!("../data/inputs/12.txt");

    advent_of_code::solve(part_one, INPUT, 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../data/examples/12.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), Some(19472200));
    }
}
