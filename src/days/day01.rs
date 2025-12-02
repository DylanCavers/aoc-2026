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
    let mut pos = 50;
    let mut answer = 0;

    // println!("{:#?}", &moves[..5.min(moves.len())]);

    for m in moves {
        match m.dir {
            Dir::Left => {
                pos = (pos - m.amount).rem_euclid(100);
            }
            Dir::Right => {
                pos = (pos + m.amount).rem_euclid(100);
            }
        }

        if pos == 0 {
            answer += 1;
        }
    }

    answer
}

fn part2(moves: &Vec<Move>) -> i64 {
    let mut pos = 50;
    let mut answer = 0;

    // println!("{:#?}", &moves[..5.min(moves.len())]);

    for m in moves {
        let diff = match m.dir {
            Dir::Left => -m.amount,
            Dir::Right => m.amount,
        };

        let (new_pos, passes) = count_passes_compact(pos, diff);

        answer += passes as i64;
        pos = new_pos;
    }

    answer
}

#[allow(dead_code)]
fn count_passes(pos: i32, diff: i32) -> (i32, i32) {
    if diff == 0 {
        return (pos.rem_euclid(100), 0);
    }

    if diff > 0 {
        let first = {
            // smallest k >= 1 such that (pos + k) % 100 == 0
            let f = (100 - (pos.rem_euclid(100))) % 100;
            if f == 0 { 100 } else { f }
        };
        if diff < first {
            ((pos + diff).rem_euclid(100), 0)
        } else {
            let more = 1 + (diff - first) / 100;
            ((pos + diff).rem_euclid(100), more)
        }
    } else {
        let d = -diff;
        let first = {
            // smallest k >= 1 such that (pos - k) % 100 == 0
            let f = pos.rem_euclid(100);
            if f == 0 { 100 } else { f }
        };
        if d < first {
            ((pos + diff).rem_euclid(100), 0)
        } else {
            let more = 1 + (d - first) / 100;
            ((pos + diff).rem_euclid(100), more)
        }
    }
}

fn count_passes_compact(pos: i32, diff: i32) -> (i32, i32) {
    let new_pos = (pos + diff).rem_euclid(100);

    let dir = diff.signum();
    let d = diff.abs();

    let first = (100 - dir * pos).rem_euclid(100);
    let first = if first == 0 { 100 } else { first };

    let passes = if d < first { 
        0 
    } else { 
        1 + (d - first) / 100 
    };

    (new_pos, passes)
}

#[derive(Debug)]
enum Dir {
    Left,
    Right,
}

#[derive(Debug)]
struct Move {
    dir: Dir,
    amount: i32,
}

fn parse_moves(input: &str) -> Vec<Move> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let (d, n) = line.split_at(1);
            let amount = n.trim().parse::<i32>().expect("invalid integer");

            let dir = match d {
                "L" => Dir::Left,
                "R" => Dir::Right,
                _ => panic!("invalid direction"),
            };

            Move { dir, amount }
        })
        .collect()
}