pub fn solve(input: &str) {
    println!("Day 2");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn waypoint_pos(waypoint: char) -> u32 {
    match waypoint {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("invalid waypoint"),
    }
}

fn part1(input: &str) -> u32 {
    let mut dist = 0;
    let mut prev = 'r';

    for c in input.chars() {
        let d = (waypoint_pos(c) + 6 - waypoint_pos(prev)) % 6;
        dist += if d == 0 { 6 } else { d };
        prev = c;
    }

    dist
}

fn part2(input: &str) -> u32 {
    let mut path: Vec<char> = input.chars().collect();

    path.sort_by_key(|&c| (6 - waypoint_pos(c)) % 6);

    part1(&path.iter().collect::<String>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("roygbv"), 11);
        assert_eq!(part1("vbgyor"), 30);
        assert_eq!(part1("vvvvvv"), 35);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }
}
