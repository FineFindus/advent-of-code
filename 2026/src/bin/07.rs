use std::collections::HashMap;

#[derive(Debug)]
enum Location<'a> {
    Point(i32, i32),
    Relative(i32, i32, &'a str),
    Between(&'a str, &'a str),
}

impl<'a> Location<'a> {
    fn from_str(s: &'a str) -> Option<Self> {
        if s.starts_with("at") {
            let (a, b) = s.trim_prefix("at ").split_once(',')?;
            return Some(Self::Point(a.parse().ok()?, b.parse().ok()?));
        } else if let Some((points, id)) = s.split_once(" from ") {
            let (a, b) = points.split_once(',')?;
            return Some(Self::Relative(a.parse().ok()?, b.parse().ok()?, id));
        } else if let Some((a, b)) = s.trim_prefix("between ").split_once(" and ") {
            return Some(Self::Between(a, b));
        }
        None
    }
}

fn resolve_point(locations: &HashMap<&str, Location>, point_id: &str) -> (i32, i32) {
    match locations.get(point_id).unwrap() {
        Location::Point(x, y) => (*x, *y),
        Location::Relative(offset_x, offset_y, p) => {
            let p = resolve_point(locations, p);
            ((p.0 + *offset_x), (p.1 + *offset_y))
        }
        Location::Between(a, b) => {
            let a = resolve_point(locations, a);
            let b = resolve_point(locations, b);
            (a.0.midpoint(b.0), a.1.midpoint(b.1))
        }
    }
}

pub fn part_one(input: &str) -> Option<(i32, i32)> {
    let locations = input
        .lines()
        .flat_map(|line| line.split_once(" is "))
        .flat_map(|(id, location)| Some((id, Location::from_str(location)?)))
        .collect::<HashMap<_, _>>();

    let shovel = resolve_point(&locations, "SHOVEL");
    Some(shovel)
}

fn solve(matrix: &[Vec<i64>], b: Vec<i64>) -> Option<Vec<Option<i64>>> {
    let rows = matrix.len();
    let columns = matrix.first()?.len();

    // build augmented matrix A | b
    let mut matrix: Vec<Vec<i64>> = matrix
        .iter()
        .zip(b)
        .map(|(row, rhs)| {
            let mut row = row.to_vec();
            row.push(rhs);
            row
        })
        .collect();

    let mut pivot_columns = vec![None; columns];
    let mut current_row = 0;

    for col in 0..columns {
        // find a pivot (first non-zero value of the current row)
        let Some(pivot_row) = (current_row..rows).find(|&row| matrix[row][col] != 0) else {
            continue;
        };
        matrix.swap(current_row, pivot_row);

        for row in 0..rows {
            if row == current_row || matrix[row][col] == 0 {
                continue;
            }
            let factor = matrix[row][col];
            let pivot = matrix[current_row][col];
            for k in 0..=columns {
                matrix[row][k] = matrix[row][k] * pivot - matrix[current_row][k] * factor;
            }

            // avoid numbers overflowing
            let g = matrix[row].iter().fold(0, |g, &v| gcd(g, v));
            if g > 1 {
                matrix[row].iter_mut().for_each(|v| *v /= g);
            }
        }

        pivot_columns[col] = Some(current_row);
        current_row += 1;
        if current_row == rows {
            break;
        }
    }

    // if `0 0 0 | c` with c != 0, the system is unsolvable
    if matrix
        .iter()
        .any(|row| row[..columns].iter().all(|&v| v == 0) && row[columns] != 0)
    {
        return None;
    }

    Some(
        (0..columns)
            .map(|col| {
                let row = pivot_columns[col]?;
                if (0..columns).any(|c| c != col && matrix[row][c] != 0) {
                    return None;
                }
                let (num, den) = (matrix[row][columns], matrix[row][col]);
                (num % den == 0).then(|| num / den)
            })
            .collect(),
    )
}

/// Computes the greatest common divisor between `a` and `b`.
fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        return a.abs();
    }

    gcd(b, a % b)
}

pub fn part_two(input: &str) -> Option<(u32, u32)> {
    let entries = input
        .lines()
        .flat_map(|line| line.split_once(" is "))
        .flat_map(|(id, loc)| Some((id, Location::from_str(loc)?)))
        .collect::<Vec<_>>();

    let mut index: HashMap<&str, usize> = HashMap::new();
    for (id, loc) in &entries {
        let next = index.len();
        index.entry(id).or_insert(next);
        match loc {
            Location::Relative(_, _, p) => {
                let next = index.len();
                index.entry(p).or_insert(next);
            }
            Location::Between(a, b) => {
                for q in [a, b] {
                    let next = index.len();
                    index.entry(q).or_insert(next);
                }
            }
            _ => {}
        }
    }
    let columns = index.len();
    let target = *index.get("X")?;

    let solve_axis = |axis: usize| -> Option<u32> {
        let mut matrix = Vec::with_capacity(entries.len());
        let mut b = Vec::new();
        for (id, loc) in &entries {
            let mut row = vec![0; columns];
            let id_index = index[id];

            match *loc {
                Location::Point(x, y) => {
                    // id = x (or y)
                    row[id_index] = 1;
                    b.push(if axis == 0 { x } else { y } as i64);
                }
                Location::Relative(dx, dy, p) => {
                    // id - p = dx (or dy)
                    row[id_index] += 1;
                    row[index[p]] -= 1;
                    b.push(if axis == 0 { dx } else { dy } as i64);
                }
                Location::Between(left, right) => {
                    // 2*id - left - right = 0
                    row[id_index] += 2;
                    row[index[left]] -= 1;
                    row[index[right]] -= 1;
                    b.push(0);
                }
            }

            matrix.push(row);
        }

        Some(solve(&matrix, b)?[target]? as u32)
    };

    Some((solve_axis(0)?, solve_axis(1)?))
}

fn main() {
    const INPUT: &str = include_str!("../data/inputs/07.txt");

    advent_of_code::solve(part_one, INPUT, 1);
    advent_of_code::solve(part_two, INPUT, 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../data/examples/07.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), Some((10185, 13797)));
    }
}
