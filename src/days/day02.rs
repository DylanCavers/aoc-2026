use crate::util::read_input;

pub fn run() {
    let input = read_input(2);
    let ids = parse_ids(&input);

    let answer1 = part1(&ids);
    let answer2 = part2(&ids);

    // println!("{:#?}", ids);

    println!("Day 1:");
    println!("  Part 1: {}", answer1);
    println!("  Part 2: {}", answer2);
}

fn part1(input: &Vec<Id>) -> i64 {
    let mut total = 0;

    for range in input {
        for n in range.first ..= range.last {
            if is_double_repeat(n) {
                total += n;
            }
        }
    }

    total
}

fn part2(input: &Vec<Id>) -> i64 {
    let mut total = 0;

    for range in input {
        for n in range.first ..= range.last {
            if is_repeating_pattern(n) {
                total += n;
            }
        }
    }

    total
}

#[derive(Debug)]
struct Id {
    first: i64,
    last: i64,
}

fn is_double_repeat(n: i64) -> bool {
    let s = n.to_string();
    let len = s.len();

    if len % 2 != 0 {
        return false;
    }

    let half = len / 2;
    let (a, b) = s.split_at(half);

    a == b
}

fn is_repeating_pattern(n: i64) -> bool {
    let s = n.to_string();
    let len = s.len();

    for k in 1..=len / 2 {
        if len % k != 0 {
            continue; // chunk must divide the length evenly
        }

        let chunk = &s[..k];

        let repeats = len / k;
        if repeats < 2 {
            continue; // must repeat at least twice
        }

        let built = chunk.repeat(repeats);
        if built == s {
            return true;
        }
    }

    false
}

fn parse_ids(input: &str) -> Vec<Id> {
    input
        .split(',')
        .filter(|s| !s.trim().is_empty())
        .map(|part| {
            let mut bounds = part.split('-');
            let first = bounds.next().unwrap().trim().parse::<i64>().unwrap();
            let last  = bounds.next().unwrap().trim().parse::<i64>().unwrap();
            Id { first, last }
        })
        .collect()
}