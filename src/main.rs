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
        _ => panic!("Day not implemented"),
    }
}