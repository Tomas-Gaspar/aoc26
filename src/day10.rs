use std::collections::{HashSet, VecDeque};

use Element::*;

pub fn solve(input: &str) {
    println!("Day 10");

    println!("Part 1: {}", part1(input));
}

enum Element {
    Path,
    Crystal,
    Robot,
    Shelter,
}

type Region = Vec<Vec<Element>>;

fn create_region(input: &str) -> Region {
    let mut region = Vec::new();
    for l in input.lines() {
        let mut line = Vec::new();
        l.chars().for_each(|c| {
            line.push(match c {
                '.' => Path,
                '#' => Crystal,
                '@' => Robot,
                'S' => Shelter,
                _ => panic!("invalid char"),
            })
        });
        region.push(line);
    }
    region
}

fn find_path(start: (usize, usize), region: &Region) -> usize {
    let mut queue = VecDeque::new();
    let mut visited = HashSet::new();
    queue.push_back((start.0, start.1, 0));
    visited.insert(start);

    let neighbors = [(0, 1), (0, -1), (1, 0), (-1, 0)];

    while !queue.is_empty() {
        let next = queue.pop_front().unwrap();
        if let Shelter = region[next.0][next.1] {
            return next.2
        }

        for n in neighbors {
            let neighbor = (
                (next.0 as i32 + n.0) as usize,
                (next.1 as i32 + n.1) as usize,
            );

            if !visited.contains(&neighbor) && !matches!(region[neighbor.0][neighbor.1], Crystal) {
                visited.insert(neighbor);
                queue.push_back((neighbor.0, neighbor.1, next.2 + 1));
            }
        }
    }

    0
}

fn cost_region(region: &Region) -> usize {
    let mut cost = 0;
    for i in 1..region.len() - 1 {
        for j in 1..region[i].len() - 1 {
            if let Robot = region[i][j] {
                cost += find_path((i, j), region);
            }
        }
    }

    cost
}

fn part1(input: &str) -> usize {
    let mut cost = 1;
    for section in input.split("\n\n") {
        cost *= cost_region(&create_region(section));
    }

    cost
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_time_print() {
        assert_eq!(
            cost_region(&create_region(
                "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################
"
            )),
            8 + 8 + 12
        );
    }

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(
                "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
"
            ),
            48384
        );
    }
}
