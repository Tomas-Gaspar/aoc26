use std::collections::{HashMap, VecDeque};

pub fn solve(input: &str) {
    println!("Day 6");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {:?}", part2(input, 2026));
}

#[derive(Clone)]
struct Vertex {
    edges: Vec<u32>,
    visited: bool,
    parent: Option<u32>,
}
type Graph = HashMap<u32, Vertex>;

fn build_graph(input: &str) -> Graph {
    let mut graph: Graph = Graph::new();
    for line in input.lines() {
        let nums: Vec<u32> = line
            .split(&['-', ','])
            .map(|n| n.parse().unwrap())
            .collect();

        for i in 0..nums.len() {
            let mut conns = if i == 0 {
                nums[1..].to_vec()
            } else {
                vec![nums[0]]
            };

            if let Some(c) = graph.get(&nums[i]) {
                conns.extend(c.edges.clone());
            }
            graph.insert(
                nums[i],
                Vertex {
                    edges: conns,
                    visited: false,
                    parent: None,
                },
            );
        }
    }
    graph
}

fn shortest_path(orig: u32, dest: u32, mut grid: Graph) -> Vec<u32> {
    let mut queue = VecDeque::new();
    queue.push_back(orig);
    grid.get_mut(&orig).unwrap().visited = true;

    while !queue.is_empty() {
        let curr = queue.pop_front().unwrap();

        if curr == dest {
            let mut path = vec![curr];
            let mut curr = curr;

            while let Some(v) = grid.get(&curr).unwrap().parent {
                path.push(v);
                curr = v;
            }
            path.reverse();

            return path;
        }

        for v in grid.get(&curr).unwrap().edges.clone() {
            let next = grid.get_mut(&v).unwrap();
            if !next.visited {
                next.visited = true;
                next.parent = Some(curr);
                queue.push_back(v);
            }
        }
    }

    vec![]
}

fn part1(input: &str) -> u32 {
    let connections = build_graph(input);

    let square_size = connections.len().isqrt();

    let corners: Vec<u32> = connections
        .iter()
        .filter(|(_, v)| v.edges.len() == 2)
        .map(|(k, _)| *k)
        .collect();

    for i in 1..=3 {
        let path = shortest_path(corners[0], corners[i], connections.clone());
        let other;

        if path.len() != square_size {
            continue;
        }

        let remaining: Vec<usize> = (1..=3).filter(|r| *r != i).collect();
        other = shortest_path(
            corners[remaining[0]],
            corners[remaining[1]],
            connections.clone(),
        );

        let center_path = shortest_path(path[path.len() / 2], other[other.len() / 2], connections);
        return center_path[center_path.len() / 2];
    }

    0
}

fn part2(input: &str, id: u32) -> (i32, i32) {
    #[cfg(test)]
    const REFERENCE: [(i32, i32); 3] = [(11, 20), (10, 22), (12, 20)];

    #[cfg(not(test))]
    const REFERENCE: [(i32, i32); 3] = [(47, 30), (29, 59), (56, 35)];

    let connections = build_graph(input);
    let square_size = connections.len().isqrt() as i32;

    let corners: Vec<u32> = connections
        .iter()
        .filter(|(_, v)| v.edges.len() == 2)
        .map(|(k, _)| *k)
        .collect();

    let c = [(0, 0), (1, 0), (0, 1), (1, 1)];
    for i in 0..c.len() {
        for j in 0..c.len() {
            if i != j {
                let mut offsets = Vec::new();
                let i1 = c[i].0 + 2 * c[i].1;
                let i2 = c[j].0 + 2 * c[j].1;

                for reference in 1..=3 {
                    let dist1 = shortest_path(corners[i1], reference, connections.clone()).len() as i32 - 1;
                    let dist2 = shortest_path(corners[i2], reference, connections.clone()).len() as i32 - 1;

                    let y = (dist1 + dist2 - (square_size - 1)) / 2;
                    let x = dist1 - y;

                    offsets.push((x, y));
                }

                let mut fail = false;
                for i in 0..3 {
                    for j in 0..3 {
                        if i != j {
                            let x_ref = REFERENCE[i].0 - REFERENCE[j].0;
                            let y_ref = REFERENCE[i].1 - REFERENCE[j].1;

                            let x_off = offsets[i].0 - offsets[j].0;
                            let y_off = offsets[i].1 - offsets[j].1;

                            if x_ref != x_off || y_ref != y_off {
                                fail = true;
                                break;
                            }
                        }
                    }
                }

                if !fail {
                    let dist1 = shortest_path(corners[i1], id, connections.clone()).len() as i32 - 1;
                    let dist2 = shortest_path(corners[i2], id, connections.clone()).len() as i32 - 1;

                    let y = (dist1 + dist2 - (square_size - 1)) / 2;
                    let x = dist1 - y;

                    let corner_coords = (
                        REFERENCE[0].0 - offsets[0].0,
                        REFERENCE[0].1 - offsets[0].1
                    );

                    return (
                        corner_coords.0 + x,
                        corner_coords.1 + y
                    )
                }
            }
        }
    }

    (0, 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 6);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE, 7), (12, 22))
    }
}
