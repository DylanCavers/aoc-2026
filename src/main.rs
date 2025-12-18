mod days;
mod util;

use days::*;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let day = args.get(1)
        .expect("Usage: cargo run -- <day>")
        .parse::<usize>()
        .expect("Day must be a number");

    match day {
        1 => day01::run(),
        2 => day02::run(),
        3 => day03::run(),
        4 => day04::run(),
        5 => day05::run(),
        6 => day06::run(),
        7 => day07::run(),
        8 => day08::run(),
        9 => day09::run(),
        10 => day10::run(),
        11 => day11::run(),
        12 => day12::run(),
        _ => panic!("Day not implemented"),
    }
}