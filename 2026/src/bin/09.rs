fn trace_mask(tile: u8) -> Option<u8> {
    match tile {
        b'|' => Some(Direction::Up as u8 | Direction::Down as u8),
        b'-' => Some(Direction::Right as u8 | Direction::Left as u8),
        b'F' => Some(Direction::Down as u8 | Direction::Right as u8),
        b'7' => Some(Direction::Down as u8 | Direction::Left as u8),
        b'L' => Some(Direction::Up as u8 | Direction::Right as u8),
        b'J' => Some(Direction::Up as u8 | Direction::Left as u8),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy)]
#[repr(u8)]
enum Direction {
    Up = 1 << 0,
    Down = 1 << 1,
    Left = 1 << 2,
    Right = 1 << 3,
}

impl Direction {
    const ALL: [Self; 4] = [Self::Up, Self::Right, Self::Down, Self::Left];

    fn invert(&self) -> Self {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    fn delta(&self) -> (isize, isize) {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }
}

fn try_place(grid: &[Vec<u8>], row: usize, col: usize, candidate: u8) -> bool {
    let rows = grid.len();
    let columns = grid[row].len();
    let candidate_mask = trace_mask(candidate).unwrap();

    for direction in Direction::ALL {
        let (dx, dy) = direction.delta();

        let neighbor_col = col as isize + dx;
        let neighbor_row = row as isize + dy;

        let candidate_connects = (candidate_mask & direction as u8) != 0;

        if neighbor_col < 0
            || neighbor_row < 0
            || neighbor_col as usize >= columns
            || neighbor_row as usize >= rows
        {
            // if a candidate connects to a out-of-bounds piece, it cannot be placed there
            if candidate_connects {
                return false;
            }
            continue;
        }

        let neighbor = grid[neighbor_row as usize][neighbor_col as usize];

        match neighbor {
            b'#' if candidate_connects => {
                return false;
            }
            // if a candidate connects to an obstruction, it cannot be placed there
            neighbor if let Some(neighbor_mask) = trace_mask(neighbor) => {
                let neighbor_connects_back = (neighbor_mask & direction.invert() as u8) != 0;
                if candidate_connects != neighbor_connects_back {
                    return false;
                }
            }
            _ => {}
        };
    }

    true
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut grid = input
        .lines()
        .map(|line| line.as_bytes().to_vec())
        .collect::<Vec<_>>();

    loop {
        let mut changed = false;
        for row in 0..grid.len() {
            for col in 0..grid[row].len() {
                let tile = grid[row][col];
                if tile != b'.' {
                    continue;
                }

                let candidates = b"|-F7LJ"
                    .iter()
                    .filter(|&&candidate| try_place(&grid, row, col, candidate))
                    .collect::<Vec<_>>();
                if candidates.len() == 1 {
                    let tile = *candidates[0];
                    grid[row][col] = tile;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    let print_time = grid
        .iter()
        .enumerate()
        .map(|(row, grid_row)| {
            grid_row
                .iter()
                .enumerate()
                .map(|(col, &tile)| {
                    let base_time = match tile {
                        b'|' => 2,
                        b'-' => 3,
                        b'F' => 5,
                        b'7' => 7,
                        b'L' => 11,
                        b'J' => 13,
                        _ => 0,
                    };
                    base_time * (1 + row as u64 + col as u64 * 1000)
                })
                .sum::<u64>()
        })
        .sum();
    Some(print_time)
}

fn follow_trace(
    grid: &[Vec<u8>],
    mut prev_row: usize,
    mut prev_col: usize,
    mut row: usize,
    mut col: usize,
) -> (usize, usize) {
    loop {
        let tile = grid[row][col];

        if tile == b'.' {
            return (row, col);
        }

        let mask = trace_mask(tile).unwrap();
        let (next_row, next_col) = Direction::ALL
            .iter()
            .filter(|&&dir| (mask & dir as u8) != 0)
            .map(|dir| dir.delta())
            .map(|(dx, dy)| (row as isize + dy, col as isize + dx))
            .map(|(row, col)| (row as usize, col as usize))
            .find(|&delta| (row != delta.0 || col != delta.1) && (delta != (prev_row, prev_col)))
            .unwrap();

        prev_row = row;
        prev_col = col;
        row = next_row;
        col = next_col;
    }
}

fn build_trace(grid: &mut [Vec<u8>]) {
    loop {
        let mut changed = false;

        for row in 0..grid.len() {
            for col in 0..grid[row].len() {
                let tile = grid[row][col];
                if tile != b'.' {
                    continue;
                }

                let mut candidates = b"|-F7LJ"
                    .iter()
                    .filter(|&&candidate| try_place(grid, row, col, candidate))
                    .collect::<Vec<_>>();

                if candidates.len() == 1 {
                    grid[row][col] = *candidates[0];
                    changed = true;
                } else {
                    candidates.retain(|&&candidate| {
                        let candidate_mask = trace_mask(candidate).unwrap();
                        let mut neighbors = Direction::ALL
                            .iter()
                            .filter(|&&dir| (candidate_mask & dir as u8) != 0)
                            .map(|dir| dir.delta())
                            .map(|(dx, dy)| (row as isize + dy, col as isize + dx))
                            .map(|(row, col)| (row as usize, col as usize))
                            .filter(|(row, col)| grid[*row][*col] != b'.');

                        let Some((neighbor_row, neighbor_col)) = neighbors.next() else {
                            return true;
                        };
                        let trace_end_point =
                            follow_trace(grid, row, col, neighbor_row, neighbor_col);

                        let candidate_points_to_end = Direction::ALL.iter().any(|&dir| {
                            if (candidate_mask & dir as u8) == 0 {
                                return false;
                            }
                            let (dx, dy) = dir.delta();
                            let target_col = col as isize + dx;
                            let target_row = row as isize + dy;
                            target_row >= 0
                                && target_col >= 0
                                && (target_row as usize, target_col as usize) == trace_end_point
                        });

                        !(trace_end_point == (row, col) || (candidate_points_to_end))
                    });

                    if candidates.len() == 1 {
                        grid[row][col] = *candidates[0];

                        changed = true;
                    }
                }
            }
        }

        if !changed {
            return;
        }
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid = input
        .lines()
        .map(|line| line.as_bytes().to_vec())
        .collect::<Vec<_>>();

    // place all forced items
    loop {
        let mut changed = false;
        for row in 0..grid.len() {
            for col in 0..grid[row].len() {
                let tile = grid[row][col];
                if tile != b'.' {
                    continue;
                }

                let candidates = b"|-F7LJ"
                    .iter()
                    .filter(|&&candidate| try_place(&grid, row, col, candidate))
                    .collect::<Vec<_>>();
                if candidates.len() == 1 {
                    let tile = *candidates[0];
                    grid[row][col] = tile;
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    build_trace(&mut grid);

    let print_time = grid
        .iter()
        .enumerate()
        .map(|(row, grid_row)| {
            grid_row
                .iter()
                .enumerate()
                .map(|(col, &tile)| {
                    let base_time = match tile {
                        b'|' => 2,
                        b'-' => 3,
                        b'F' => 5,
                        b'7' => 7,
                        b'L' => 11,
                        b'J' => 13,
                        _ => 0,
                    };
                    base_time * (1 + row as u64 + col as u64 * 1000)
                })
                .sum::<u64>()
        })
        .sum();

    Some(print_time)
}

fn main() {
    const INPUT: &str = include_str!("../data/inputs/09.txt");

    advent_of_code::solve(part_one, INPUT, 1);
    advent_of_code::solve(part_two, INPUT, 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../data/examples/09.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), Some(290521));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), Some(662985));
    }
}
