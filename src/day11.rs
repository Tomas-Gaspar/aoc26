use Comparison::*;
use Instruction::*;

pub fn solve(input: &str) {
    println!("Day 11");

    println!("Part 1: {}", part1(input));
}

enum Comparison {
    Less(i64),
    Greater(i64),
}
enum Instruction {
    Add(i64, Option<Comparison>),
    Sub(i64, Option<Comparison>),
}

fn parse_instruction(input: &str) -> Instruction {
    let parts: Vec<&str> = input.split_ascii_whitespace().collect();

    let comparison;
    if parts.len() > 5 {
        let n = parts[8].parse().unwrap();
        comparison = Some(if parts[7] == "<" { Less(n) } else { Greater(n) });
    } else {
        comparison = None;
    }

    if parts[0] == parts[2] {
        let n = parts[4].parse().unwrap();
        Add(n, comparison)
    } else {
        let n = parts[2].parse().unwrap();
        Sub(n, comparison)
    }
}

fn part1(input: &str) -> i64 {
    let mut acc = 2026;

    for l in input.lines() {
        let i = parse_instruction(l);

        match i {
            Add(n, c) => {
                if c.map_or(true, |comparison| match comparison {
                    Less(n) => acc < n,
                    Greater(n) => acc > n,
                }) {
                    acc += n;
                }
            }
            Sub(n, c) => {
                if c.map_or(true, |comparison| match comparison {
                    Less(n) => acc < n,
                    Greater(n) => acc > n,
                }) {
                    acc = n - acc;
                }
            }
        }
    }

    acc
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 3545);
    }
}
