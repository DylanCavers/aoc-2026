use crate::util::read_input;

pub fn run() {
    let input = read_input(1);
    let moves = parse_moves(&input);

    let answer1 = part1(&moves);
    let answer2 = part2(&moves);

    println!("Day 1:");
    println!("  Part 1: {}", answer1);
    println!("  Part 2: {}", answer2);
}

fn part1(moves: &Vec<Move>) -> i64 {
    let mut answer = 0;
    answer
}

fn part2(moves: &Vec<Move>) -> i64 {
    let mut answer = 0;
    answer
}


fn parse_moves(input: &str) -> Vec<Move> {
    
}