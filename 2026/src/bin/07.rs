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
            (p.0 + *offset_x, p.1 + *offset_y)
        }
        Location::Between(a, b) => {
            let a = resolve_point(locations, a);
            let b = resolve_point(locations, b);
            (a.0.midpoint(b.0), a.1.midpoint(b.1))
        }
    }
}

pub fn part_one(input: &str) -> Option<(u32, u32)> {
    let locations = input
        .lines()
        .flat_map(|line| line.split_once(" is "))
        .flat_map(|(id, location)| Some((id, Location::from_str(location)?)))
        .collect::<HashMap<_, _>>();

    let shovel = resolve_point(&locations, "SHOVEL");
    Some((shovel.0 as u32, shovel.1 as u32))
}

pub fn part_two(_input: &str) -> Option<u32> {
    None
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

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), None);
    }
}
