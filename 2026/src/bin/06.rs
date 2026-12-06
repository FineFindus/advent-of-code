use std::collections::{HashMap, HashSet, VecDeque};

pub fn part_one(input: &str) -> Option<u32> {
    let graph: HashMap<&str, Vec<&str>> = input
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
        });

    let corners = graph
        .iter()
        .filter_map(|(light, connections)| (connections.len() == 2).then_some(light));

    let mut visited = HashSet::with_capacity(graph.len());
    let mut queue = VecDeque::new();
    visited.extend(corners.clone());
    queue.extend(corners);
    let mut last_node = None;
    while let Some(node) = queue.pop_front() {
        let neighbors = &graph[node];

        for neighbor in neighbors {
            if visited.insert(neighbor) {
                queue.push_back(neighbor);
            }
        }
        let all_visited_neighbors = neighbors.iter().all(|node| visited.contains(node));
        if all_visited_neighbors {
            last_node = Some(node);
        }
    }
    last_node.and_then(|node| node.parse::<u32>().ok())
}

pub fn part_two(_input: &str) -> Option<u32> {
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
        assert_eq!(part_two(EXAMPLE), None);
    }
}
