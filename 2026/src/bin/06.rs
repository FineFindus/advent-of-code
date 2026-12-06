use std::collections::{HashMap, HashSet, VecDeque};

fn build_graph(input: &str) -> HashMap<&str, Vec<&str>> {
    input
        .lines()
        .flat_map(|line| line.split_once('-'))
        .flat_map(|(light, connections)| {
            connections
                .split(',')
                .flat_map(move |neighbor| [(light, neighbor), (neighbor, light)])
        })
        .fold(HashMap::new(), |mut graph, (a, b)| {
            graph.entry(a).or_default().push(b);
            graph
        })
}

pub fn part_one(input: &str) -> Option<u32> {
    let graph = build_graph(input);

    let corners = graph
        .iter()
        .filter_map(|(light, connections)| (connections.len() == 2).then_some(light));

    let mut visited = HashSet::with_capacity(graph.len());
    visited.extend(corners.clone());

    let mut queue = VecDeque::<&str>::new();
    queue.extend(corners);

    let mut last_node = None;
    while let Some(node) = queue.pop_front() {
        last_node = Some(node);
        queue.extend(graph[node].iter().filter(|node| visited.insert(*node)))
    }

    last_node.and_then(|node| node.parse::<u32>().ok())
}

pub fn part_two(input: &str) -> Option<(u32, u32)> {
    let graph = build_graph(input);

    let mut corners = graph
        .iter()
        .filter_map(|(&light, connections)| (connections.len() == 2).then_some(light));

    let start = corners.next().unwrap();
    let mut visited = HashSet::from([start]);
    let mut parent: HashMap<&str, &str> = HashMap::new();
    let mut queue = VecDeque::from([start]);

    let mut found_end = None;
    while let Some(node) = queue.pop_front() {
        if node != start && graph[node].len() == 2 {
            found_end = Some(node);
            break;
        }

        for &neighbor in &graph[node] {
            if visited.insert(neighbor) {
                parent.insert(neighbor, node);
                queue.push_back(neighbor);
            }
        }
    }

    let mut path = Vec::new();
    let mut cur = found_end.unwrap();
    path.push(cur);
    while let Some(&prev) = parent.get(cur) {
        path.push(prev);
        cur = prev;
    }
    path.reverse();

    let mut coordinates = HashMap::new();

    let mut next_path = Vec::with_capacity(path.len());
    let mut row_index = 0;
    loop {
        next_path.clear();
        let mut done = false;
        for (index, node) in path.iter().enumerate() {
            coordinates.insert(*node, (row_index, index as u32));

            let Some(neighbor) = graph[node]
                .iter()
                .find(|node| !coordinates.contains_key(*node) && path.get(index + 1) != Some(node))
            else {
                done = true;
                continue;
            };

            next_path.push(*neighbor);
        }
        if done {
            break;
        }
        std::mem::swap(&mut next_path, &mut path);
        row_index += 1;
    }

    let (p1, p2, p3, target) = if cfg!(test) {
        (("1", (11, 20)), ("2", (10, 22)), ("3", (12, 20)), "7")
    } else {
        (("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35)), "2026")
    };

    let (r1, c1) = coordinates.get(p1.0).map(|&(r, c)| (r as i64, c as i64))?;
    let (r2, c2) = coordinates.get(p2.0).map(|&(r, c)| (r as i64, c as i64))?;
    let (r3, c3) = coordinates.get(p3.0).map(|&(r, c)| (r as i64, c as i64))?;
    let (rt, ct) = coordinates
        .get(target)
        .map(|&(r, c)| (r as i64, c as i64))?;
    let d12 = (p2.1.0 - p1.1.0, p2.1.1 - p1.1.1);
    let d13 = (p3.1.0 - p1.1.0, p3.1.1 - p1.1.1);

    for swap in [false, true] {
        for sx in [-1_i64, 1] {
            for sy in [-1_i64, 1] {
                let orient = |r: i64, c: i64| {
                    let (a, b) = if swap { (c, r) } else { (r, c) };
                    (a * sx, b * sy)
                };

                let (u1, v1) = orient(r1, c1);
                let (u2, v2) = orient(r2, c2);
                let (u3, v3) = orient(r3, c3);

                if (u2 - u1, v2 - v1) == d12 && (u3 - u1, v3 - v1) == d13 {
                    let (ut, vt) = orient(rt, ct);
                    let x = u32::try_from(p1.1.0 + (ut - u1)).ok()?;
                    let y = u32::try_from(p1.1.1 + (vt - v1)).ok()?;
                    return Some((x, y));
                }
            }
        }
    }

    None
}

fn main() {
    const INPUT: &str = include_str!("../data/inputs/06.txt");

    advent_of_code::solve(part_one, INPUT, 1);
    advent_of_code::solve(part_two, INPUT, 2);
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!("../data/examples/06.txt");

    #[test]
    fn test_part_one() {
        assert_eq!(part_one(EXAMPLE), Some(6));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE), Some((12, 22)));
    }
}
