mod day01;
mod day02;
mod day03;
mod day04;
mod day05;
mod day06;
mod day07;
mod day08;
mod day09;
mod day10;
mod day11;

fn main() {
    let day: u32 = std::env::args()
        .nth(1)
        .expect("usage: cargo run -- <day>")
        .parse()
        .expect("day must be a number");

    let path = format!("inputs/day{day:02}.txt");
    let input =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("could not read {path}: {e}"));
    let input = input.trim();

    match day {
        1 => day01::solve(input),
        2 => day02::solve(input),
        3 => day03::solve(input),
        4 => day04::solve(input),
        5 => day05::solve(input),
        6 => day06::solve(input),
        7 => day07::solve(input),
        8 => day08::solve(input),
        9 => day09::solve(input),
        10 => day10::solve(input),
        11 => day11::solve(input),
        _ => println!("Day {day} not solved yet"),
    }
}
