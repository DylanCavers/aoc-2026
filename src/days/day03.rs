use crate::util::read_input;

pub fn run() {
    let input = read_input(3);
    let banks = parse_input(&input);

    let answer1 = part1(&banks);
    let answer2 = part2(&banks);

    // println!("{:#?}", banks);

    println!("Day 3:");
    println!("  Part 1: {}", answer1);
    println!("  Part 2: {}", answer2);
}

fn part1(banks: &[Bank]) -> i64 {
    let mut total_joltage = 0;

    for bank in banks {
        total_joltage += get_bank_voltage_v1(&bank)
    }

    total_joltage
}

fn part2(banks: &[Bank]) -> i64 {
    let mut total_joltage = 0;

    for bank in banks {
        total_joltage += get_bank_voltage_v2(&bank)
    }

    total_joltage
}

fn get_bank_voltage_v1(bank: &Bank) -> i64 {
    let mut max: i32 = 0;

    for i in 0..bank.batteries.len() {
        for j in i+1..bank.batteries.len() {
            let number = bank.batteries[i] * 10 + bank.batteries[j];
            if number > max {
                max = number;
            }
        }
    }

    max as i64
}

fn get_bank_voltage_v2(bank: &Bank) -> i64 {
    let n = bank.batteries.len();

    let mut stack = Vec::with_capacity(12);
    let mut to_remove = n - 12;

    for &battery in &bank.batteries {
        while let Some(&last) = stack.last() {
            if battery > last && to_remove > 0 {
                stack.pop();
                to_remove -= 1;
            } else {
                break;
            }
        }
        stack.push(battery);
    }

    stack.truncate(12);
    stack.iter().fold(0, |acc, &d| acc * 10 + d as i64)
}

#[derive(Debug)]
struct Bank {
    batteries: Vec<i32>,
}

fn parse_input(input: &str) -> Vec<Bank> {
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let batteries = line.chars()
            .map(|c| c.to_digit(10).unwrap() as i32)
            .collect();
            Bank { batteries }
        })
        .collect()
}