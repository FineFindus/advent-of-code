#[derive(Debug)]
struct Grid<'a> {
    data: Vec<&'a [u8]>,
}

impl<'a> Grid<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            data: input
                .lines()
                .map(|line| line.trim().as_bytes())
                .collect::<Vec<_>>(),
        }
    }

    fn at(&self, x: isize, y: isize) -> Option<u8> {
        if y < 0 || x < 0 {
            return None;
        }

        self.get(x as usize, y as usize)
    }

    fn get(&self, x: usize, y: usize) -> Option<u8> {
        if y >= self.data.len() || x >= self.data[y].len() {
            return None;
        }

        Some(self.data[y][x])
    }
}

pub fn part_one(input: &str) -> Option<u32> {
    let grid = Grid::new(input);

    let mut squares = 0;
    for (y, row) in grid.data.iter().enumerate() {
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
                    grid.get(x + next_tree_index + i, y),
                    // bottom left
                    grid.get(x, y + next_tree_index + i),
                    // bottom right
                    grid.get(x + next_tree_index + i, y + next_tree_index + i),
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

pub fn part_two(input: &str) -> Option<u32> {
    let grid = Grid::new(input);

    let mut squares = 0;
    for (y, row) in grid.data.iter().enumerate() {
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
                    grid.get(x + next_tree_index + i, y),
                    // bottom left
                    grid.get(x, y + next_tree_index + i),
                    // bottom right
                    grid.get(x + next_tree_index + i, y + next_tree_index + i),
                ];

                if corners.iter().all(|&t| t == Some(b'#')) {
                    squares += 1;
                }
                i += next_tree_index + 1;
            }

            for i in 1..row.len() as isize {
                for j in 1..row.len() as isize {
                    let corners = [
                        // top right
                        grid.at(x as isize + j, y as isize - i),
                        // bottom left
                        grid.at(x as isize + j + i, y as isize - i + j),
                        // bottom right
                        grid.at(x as isize + j + i - j, y as isize - i + j + i),
                    ];

                    if corners.iter().all(|&t| t == Some(b'#')) {
                        squares += 1;
                    }
                }
            }
        }
    }

    Some(squares)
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
        assert_eq!(part_two(EXAMPLE), Some(50));
    }
}
