use std::fs;

pub fn read_input(day: usize) -> String {
    let path = format!("inputs/day{:02}.txt", day);
    fs::read_to_string(path).expect("Input file missing")
}