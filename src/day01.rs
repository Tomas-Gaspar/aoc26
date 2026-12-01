use std::collections::HashMap;

pub fn solve(input: &str) {
    println!("Day 1");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> i32 {
    let ids: Vec<i32> = input
        .split_ascii_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();

    let mut freq = HashMap::new();
    for id in ids {
        *freq.entry(id).or_insert(0) += 1;
    }

    let mut highest_freq: [(i32, u32); 3] = [(0, 0), (0, 0), (0, 0)];

    for (id, f) in freq {
        for i in 0..3 {
            if f > highest_freq[i].1 {
                for j in ((i + 1)..3).rev() {
                    highest_freq[j] = highest_freq[j - 1];
                }
                highest_freq[i] = (id, f);
                break;
            }
        }
    }

    highest_freq.iter().fold(1, |acc, (k, _)| acc * k)
}

fn part2(input: &str) -> i32 {
    let ids: Vec<i32> = input
        .split_ascii_whitespace()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();
    
    let mut freq= HashMap::new();
    for id in ids {
        *freq.entry(id).or_insert(1) += 1;
    }

    let mut counts: Vec<(i32, i32)> = freq.into_iter().collect();
    counts.sort_by(|a, b| a.1.cmp(&b.1));
    counts.iter().take(3).map(|(id, _)| id).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), 186276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), 193050);
    }
}
