pub fn solve(input: &str) {
    println!("Day 8");

    let mut values = input.lines().map(|l| l.split_once(": ").unwrap().1);

    let seed = values.next().unwrap();
    let start: usize = values.next().unwrap().parse().unwrap();
    let length: usize = values.next().unwrap().parse().unwrap();

    println!("Part 1: {}", part1(seed, start, length));
    println!("Part 2: {}", part2(seed, start, length));
}

fn part1(seed: &str, start: usize, length: usize) -> String {
    let mut password: Vec<char> = seed.chars().collect();
    let mut step = 1;
    while password.len() < start + length {
        let ext = password[step-1..2*step-1].to_vec();
        for c in ext.iter().rev() {
            password.push(*c);
        }

        step += 1;
    }

    let pass: String = password[start-1..start-1+length].iter().collect();
    pass
}

fn part2(seed: &str, start: usize, length: usize) -> String {
    let start = start + 100000000000000;

    let mut curr_len = seed.len();
    let mut step = 0;

    while curr_len < start + length - 1 {
        step += 1;
        curr_len += step;
    }
    
    let origin = part1(seed, step - 1, step);
    
    let offset = start - (curr_len - step) - 2;
    let origin_rev: String = origin.chars().rev().collect();
    String::from(&origin_rev[offset..offset+length])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("abcde", 60, 8),"dceacbed");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("abcde", 60, 8), "edebcaac");
    }
}
