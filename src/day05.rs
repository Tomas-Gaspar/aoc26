use std::{collections::HashSet};

pub fn solve(input: &str) {
    println!("Day 5");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

enum Op {
    Digit(u8),
    Mult(u8),
    Div(u8),
    Sub(u8, u8),
    Oct,
    Bksp,
}

impl From<&str> for Op {
    fn from(s: &str) -> Self {
        match s {
            "[oct]" => Op::Oct,
            "[bksp]" => Op::Bksp,
            _ if s.starts_with("[*") => {
                let n = s[2..s.len() - 1].parse().unwrap();
                Op::Mult(n)
            }
            _ if s.starts_with("[/") => {
                let n = s[2..s.len() - 1].parse().unwrap();
                Op::Div(n)
            }
            _ if s.contains("->") => {
                let n1 = s[1..=1].parse().unwrap();
                let n2 = s[4..=4].parse().unwrap();
                Op::Sub(n1, n2)
            }
            _ => {
                let n = s[1..=1].parse().unwrap();
                Op::Digit(n)
            }
        }
    }
}

fn operate(value: u32, op: &Op) -> u32 {
    match *op {
        Op::Digit(n) => value * 10 + n as u32,
        Op::Mult(n) => value * n as u32,
        Op::Div(n) => value / n as u32,
        Op::Sub(n1, n2) => {
            if value == 0 && n1 == 0 {
                return n2 as u32;
            }

            let mut num = value;
            let mut res = 0;
            let mut multi = 1;
            while num > 0 {
                let d = num % 10;
                if d == n1 as u32 {
                    res += multi * n2 as u32;
                } else {
                    res += multi * d;
                }
                num /= 10;
                multi *= 10;
            }
            res
        }
        Op::Oct => format!("{:o}", value).parse().unwrap(),
        Op::Bksp => value / 10,
    }
}

pub fn part1(input: &str) -> u32 {
    let ops: Vec<Op> = input
        .split_ascii_whitespace()
        .map(|op| Op::from(op))
        .collect();
    let mut results = HashSet::new();

    for i in 0..ops.len() {
        let res1 = operate(0, &ops[i]);
        results.insert(res1);
        for j in 0..ops.len() {
            let res2 = operate(res1, &ops[j]);
            results.insert(res2);
            for k in 0..ops.len() {
                let res3 = operate(res2, &ops[k]);
                results.insert(res3);
            }
        }
    }

    results.iter().sum()
}

fn part2(input: &str) -> u32 {
    let ops: Vec<Op> = input
        .split_ascii_whitespace()
        .map(|op| Op::from(op))
        .collect();

    let mut i = 0;
    let mut curr_vals = vec![0];
    let mut new_vals: HashSet<u32> = HashSet::new();
    let mut results = HashSet::new();

    loop {
        for val in &curr_vals {
            let mut prev = *val;

            loop {
                let res = operate(prev, &ops[i]);
                if res > 9999 || res == prev {
                    break;
                }
                new_vals.insert(res);
                prev = res;
            }
        }

        i += 1;
        if i == ops.len() {
            if results.is_superset(&new_vals) {
                break;
            } else {
                i = 0;
                curr_vals = new_vals.difference(&results).copied().collect();
                results.extend(new_vals.iter().copied());
                new_vals = HashSet::new();
            }
        }
    }

    results.iter().sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("[9] [*9] [/2] [1->9] [oct] [bksp]"), 4268);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("[9] [*9] [/2] [1->9] [oct] [bksp]"), 35332647);
    }
}
