use std::fmt::Debug;

use Tile::*;

pub fn solve(input: &str) {
    println!("Day 9");

    println!("Part 1: {}", part1(input));
}

#[derive(Clone)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Debug for Tile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Obstruction => f.write_str("#"),
            Damaged => f.write_str("."),
            Vertical => f.write_str("|"),
            Horizontal => f.write_str("-"),
            TopLeft => f.write_str("F"),
            TopRight => f.write_str("7"),
            BottomLeft => f.write_str("L"),
            BottomRight => f.write_str("J"),
        }
    }
}

impl Tile {
    pub fn connects_left(&self) -> bool {
        matches!(self, Horizontal | TopRight | BottomRight)
    }

    pub fn connects_right(&self) -> bool {
        matches!(self, Horizontal | TopLeft | BottomLeft)
    }

    pub fn connects_down(&self) -> bool {
        matches!(self, Vertical | TopLeft | TopRight)
    }

    pub fn connects_up(&self) -> bool {
        matches!(self, Vertical | BottomLeft | BottomRight)
    }
}

type Board = Vec<Vec<Tile>>;

fn create_board(input: &str) -> Board {
    let mut board = Vec::new();

    let border = vec![Obstruction; input.lines().next().unwrap().len() + 2];
    board.push(border.clone());

    for l in input.lines() {
        let mut line = vec![Obstruction];
        l.chars().for_each(|c| {
            line.push(match c {
                '#' => Obstruction,
                '.' => Damaged,
                '|' => Vertical,
                '-' => Horizontal,
                'F' => TopLeft,
                '7' => TopRight,
                'L' => BottomLeft,
                'J' => BottomRight,
                _ => panic!("invalid character"),
            })
        });
        line.push(Obstruction);

        board.push(line);
    }

    board.push(border);

    board
}

fn cost_board(board: Board) -> usize {
    let cost_tile = |tile: &Tile| match tile {
        Vertical => 2,
        Horizontal => 3,
        TopLeft => 5,
        TopRight => 7,
        BottomLeft => 11,
        BottomRight => 13,
        _ => 0,
    };

    let mut cost = 0;
    for i in 1..board.len() - 1 {
        for j in 1..board.len() - 1 {
            cost += cost_tile(&board[i][j]) * (i + (j - 1) * 1000);
        }
    }

    cost
}

fn check_connections(i: usize, j: usize, board: &Board) -> Option<Tile> {
    let directions = [(0, -1), (0, 1), (-1, 0), (1, 0)];
    let funcs = [Tile::connects_right, Tile::connects_left, Tile::connects_down, Tile::connects_up];

    let decide_dir = |dir1, dir2| match (dir1, dir2) {
                            (0, 1) | (1, 0) => Some(Horizontal),
                            (0, 2) | (2, 0) => Some(BottomRight),
                            (0, 3) | (3, 0) => Some(TopRight),
                            (1, 2) | (2, 1) => Some(BottomLeft),
                            (1, 3) | (3, 1) => Some(TopLeft),
                            (2, 3) | (3, 2) => Some(Vertical),
                            _ => unreachable!("invalid combo")
                        };

    let mut cant_connect = true;
    for (id, dir) in directions.iter().enumerate() {
        let tile = &board[(i as i32 + dir.0) as usize][(j as i32 + dir.1) as usize];
        if funcs[id](tile) {
            cant_connect = false;
            let mut available = Vec::new();
            for f in 0..4 {
                if f != id {
                    let dir = directions[f];
                    let dest = &board[(i as i32 + dir.0) as usize][(j as i32 + dir.1) as usize];

                    if funcs[f](dest) {
                        return decide_dir(id, f);
                    }

                    if matches!(dest, Damaged) {
                        available.push(f);
                    }
                }
            }

            if available.len() == 1 {
                return decide_dir(id, available[0]);
            }
        }
    }

    if cant_connect {
        let mut connectable = Vec::new();
        for i1 in 0..4 {
            let dir = directions[i1];
            let dest = &board[(i as i32 + dir.0) as usize][(j as i32 + dir.1) as usize];
            if matches!(dest, Damaged) {
                connectable.push(i1);
            }
        }
        if connectable.len() == 2 {
            return decide_dir(connectable[0], connectable[1]);
        }
    }

    None
}

fn part1(input: &str) -> usize {
    let mut board = create_board(input);

    loop {
        let mut change = false;

        for i in 1..board.len() - 1 {
            for j in 1..board.len() - 1 {
                if let Damaged = board[i][j] {
                    if let Some(val) = check_connections(i, j, &board) {
                        board[i][j] = val;
                        change = true;
                    }
                }
            }
        }

        if !change {
            break;
        }
    }

    cost_board(board)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_time_print() {
        assert_eq!(
            cost_board(create_board(
                "\
F-7
|#|
L-J
"
            )),
            50104
        );
        assert_eq!(
            cost_board(create_board(
                "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
"
            )),
            1853455
        );
    }

    #[test]
    fn test_part1() {
        assert_eq!(
            part1(
                "\
...#..
......
F...F.
L..7..
......
...#..
"
            ),
            290521
        );

        assert_eq!(
            part1(
                "\
F-7
|#|
L-J
"
            ),
            50104
        );

        assert_eq!(
            part1(
                "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
"
            ),
            1853455
        );
    }
}
