pub fn solve(input: &str) {
    println!("Day 3");

    println!("Part 1: {}", part1(input));
    println!("Part 2: {}", part2(input));
}

fn part1(input: &str) -> u32 {
    let mut squares = 0;

    let layout: Vec<_> = input
        .split_ascii_whitespace()
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect();

    for i in 0..(layout.len() - 1) {
        for j in 0..(layout[i].len() - 1) {
            if layout[i][j] != '#' {
                continue;
            }
            for k in 1..(layout[i].len() - j) {
                if i + k > layout.len() - 1 {
                    break;
                }

                if layout[i][j+k] == '#' && layout[i+k][j] == '#' && layout[i+k][j+k] == '#' {
                    squares += 1;
                }
            }
        }
    }

    squares
}

fn part2(input: &str) -> u32 {
    let mut squares = 0;

    let layout: Vec<_> = input
        .split_ascii_whitespace()
        .map(|l| l.chars().collect::<Vec<char>>())
        .collect();

    for i in 0..(layout.len() - 1) {
        for j in 0..(layout[i].len() - 1) {
            if layout[i][j] != '#' {
                continue;
            }

            for i1 in i..layout.len() {
                for j1 in (j+1)..layout[i].len() {
                    if layout[i1][j1] != '#' {
                        continue;
                    }
                    
                    let offset = (i1 - i, j1 - j);
                    if offset.0 > j  || i + offset.1 > layout.len() - 1 {
                        continue;
                    }                    

                    let third = (i + offset.1, j - offset.0);
                    let fourth = (third.0 + offset.0, third.1 + offset.1);
                    
                    if fourth.0 > layout.len() - 1 || fourth.1 > layout[1].len() - 1 {
                        continue;
                    }

                    if layout[third.0][third.1] == '#' && layout[fourth.0][fourth.1] == '#' {
                        squares += 1;
                    }
                }
            }
        }
    }

    squares
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(
                "\
#...#
.....
.....
.....
#...#
"
            ),
            1
        );

        assert_eq!(
            part1(
                "\
.#..#
.....
.....
.#..#
.....
"
            ),
            1
        );

        assert_eq!(
            part1(
                "\
.....
.....
.##..
.##..
.....
"
            ),
            1
        );

        assert_eq!(
            part1(
                "\
#.###
.##.#
##.##
.#.#.
.##.#
"
            ),
            1
        );

        assert_eq!(
            part1(
                "\
#..#
.##.
.##.
#..#
"
            ),
            2
        );

        assert_eq!(
            part1(
                "\
#...#
.....
..#.#
.....
#.#.#
"
            ),
            2
        );

        assert_eq!(
            part1(
                "\
#...#..
.......
..#...#
.......
#...#..
.......
..#...#
"
            ),
            2
        );

        assert_eq!(
            part1(
                "\
.##..
.##.#
.....
#.##.
..##.
"
            ),
            2
        );

        assert_eq!(
            part1(
                "\
#.#.#
.....
#.#.#
.....
#.#.#
"
            ),
            5
        );

        assert_eq!(
            part1(
                "\
#####
#####
#####
#####
#####
"
            ),
            30
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(
            part2(
                "\
#...#
.....
.....
.....
#...#
"
            ),
            1
        );

        assert_eq!(
            part2(
                "\
.#...
....#
.....
#....
...#.
"
            ),
            1
        );

        assert_eq!(
            part2(
                "\
..#..
.....
#...#
.....
..#..
"
            ),
            1
        );

        assert_eq!(
            part2(
                "\
....#..
.......
#......
.......
......#
.......
..#....
"
            ),
            1
        );

        assert_eq!(
            part2(
                "\
#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
"
            ),
            6
        );

        assert_eq!(
            part2(
                "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
"
            ),
            6
        );

        assert_eq!(
            part2(
                "\
#.###
.##.#
##.##
.#.#.
.##.#
"
            ),
            5
        );

        assert_eq!(
            part2(
                "\
#######
#######
#######
#######
#######
#######
#######
"
            ),
            196
        );
    }
}
