fn grid_at(grid: &[&[u8]], y: usize, x: usize) -> Option<u8> {
    if y >= grid.len() {
        return None;
    }

    if x >= grid[y].len() {
        return None;
    }

    Some(grid[y][x])
}

pub fn part_one(input: &str) -> Option<u32> {
    let grid = input
        .lines()
        .map(|line| line.trim().as_bytes())
        .collect::<Vec<_>>();

    let mut squares = 0;
    for (y, row) in grid.iter().enumerate() {
        for (x, &val) in row.iter().enumerate() {
            if val == b'.' {
                continue;
            }

            // scan right until next tree
            let mut i = 1;
            loop {
                if i == row.len() {
                    break;
                }

                let Some(next_tree_index) = row.iter().skip(x + i).position(|v| v == &b'#') else {
                    i += 1;
                    continue;
                };

                let corners = [
                    // top right
                    grid_at(&grid, y, x + next_tree_index + i),
                    // bottom left
                    grid_at(&grid, y + next_tree_index + i, x),
                    // bottom right
                    grid_at(&grid, y + next_tree_index + i, x + next_tree_index + i),
                ];

                if corners.iter().all(|&t| t == Some(b'#')) {
                    squares += 1;
                }
                i += next_tree_index + 1;
            }
        }
    }

    Some(squares)
}

pub fn part_two(_input: &str) -> Option<u32> {
    None
}

fn main() {
    const INPUT: &str = include_str!("../data/inputs/03.txt");

    advent_of_code::solve(part_one, INPUT, 1);
    advent_of_code::solve(part_two, INPUT, 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../data/examples/03.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), Some(30));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), None);
    }
}
