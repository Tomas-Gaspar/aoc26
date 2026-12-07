use std::collections::HashMap;

use crate::day07::Instruction::{Between, Coords, Offset};

pub fn solve(input: &str) {
    println!("Day 7");

    println!("Part 1: {:?}", part1(input));
}

enum Instruction {
    Coords(i32, i32),
    Offset(String, i32, i32),
    Between(String, String),
}

fn parse_num_pair(pair: &str) -> (i32, i32) {
    let mut nums = pair.split(',');
    (
        nums.next().unwrap().parse::<i32>().unwrap(),
        nums.next().unwrap().parse::<i32>().unwrap(),
    )
}

fn build_instructions(input: &str) -> HashMap<&str, Instruction> {
    let mut instructions = HashMap::new();

    for line in input.lines() {
        let parts = line.split_ascii_whitespace().collect::<Vec<&str>>();
        let inst;

        match parts.len() {
            4 => {
                let (x, y) = parse_num_pair(parts[3]);
                inst = Coords(x, y);
            }
            5 => {
                let (x, y) = parse_num_pair(parts[2]);
                inst = Offset(String::from(parts[4]), x, y);
            }
            6 => {
                inst = Between(String::from(parts[3]), String::from(parts[5]));
            }
            _ => panic!("invalid instruction"),
        }

        instructions.insert(parts[0], inst);
    }

    instructions
}

fn follow_instruction(label: &str, instructions: &HashMap<&str, Instruction>) -> (i32, i32) {
    match instructions.get(label).unwrap() {
        Coords(x, y) => (*x, *y),
        Offset(l, x, y) => {
            let coords = follow_instruction(l, instructions);
            (coords.0 + x, coords.1 + y)
        }
        Between(l1, l2) => {
            let coords_1 = follow_instruction(l1, instructions);
            let coords_2 = follow_instruction(l2, instructions);
            let diff = ((coords_1.0 - coords_2.0) / 2, (coords_1.1 - coords_2.1) / 2);
            (coords_2.0 + diff.0, coords_2.1 + diff.1)
        }
    }
}

fn part1(input: &str) -> (i32, i32) {
    let instructions = build_instructions(input);

    follow_instruction("SHOVEL", &instructions)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(
                "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B"
            ),
            (10185, 13797)
        );
    }
}
