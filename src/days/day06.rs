use crate::util::read_input;

pub fn run() {
    let input = read_input(6);
    let eqs = parse_input(&input);

    let answer1 = calc(&eqs);

    let eqs_2 = parse_input_2(&input);
    let answer2 = calc(&eqs_2);

    println!("Day 1:");
    println!("  Part 1: {}", answer1);
    println!("  Part 2: {}", answer2);
}

fn calc(eqs: &Vec<Equation>) -> i64 {
    eqs.iter().map(|equation| {
        match equation.operation {
            '+' => equation.numbers.iter().sum::<i64>(),
            '*' => equation.numbers.iter().product::<i64>(),
            _ => panic!("unknown op"),
        }
    }).sum::<i64>()
}

struct Equation {
    numbers: Vec<i64>,
    operation: char,
}

fn parse_input(input: &str) -> Vec<Equation> {
    let grid: Vec<Vec<&str>> = input
        .lines()
        .map(|line| line.split_whitespace().collect())
        .collect();

    let rows = grid.len();
    let cols = grid[0].len();

    let mut equations = Vec::new();
    
    for col in 0..cols {
        let mut numbers = Vec::with_capacity(3);

        for row in 0..rows-1 {
            let num: i64 = grid[row][col].parse().unwrap();
            numbers.push(num);
        }

        let operation = grid[rows-1][col]
            .chars()
            .next()
            .unwrap();

        equations.push(Equation {
            numbers,
            operation,
        });
    }

    equations
}

fn parse_input_2(input: &str) -> Vec<Equation> {
    let lines: Vec<&str> = input.lines().filter(|l| !l.trim().is_empty()).collect();
    let num_rows = lines.len();
    let max_width = lines.iter().map(|l| l.len()).max().unwrap();

    let mut matrix: Vec<Vec<char>> = Vec::new();
    for line in &lines {
        let mut row: Vec<char> = line.chars().collect();
        row.resize(max_width, ' ');
        matrix.push(row);
    }

    let mut equations: Vec<Equation> = Vec::new();
    let mut cur_nums = Vec::new();
    let mut cur_op: char = ' ';

    for col in 0..max_width {
        let op_ch = matrix[num_rows - 1][col];
        let all_whitespace = matrix[..num_rows - 1].iter().all(|r| r[col] == ' ');

        if all_whitespace {
            equations.push({Equation {numbers: cur_nums.clone(), operation: cur_op}});
            cur_nums = Vec::new();
        } else {
            if op_ch != ' ' {
                cur_op = op_ch;
            } 

            let digits: Vec<char> = (0..num_rows-1).map(|row| matrix[row][col]).collect();

            cur_nums.push(
                digits
                    .iter()
                    .filter(|c| !c.is_whitespace())
                    .fold(0i64, |acc, c| {
                    let digit = c.to_digit(10).expect("Non-digit character found") as i64;
                    acc * 10 + digit
                })
            );
        }
    }
    equations.push({Equation {numbers: cur_nums.clone(), operation: cur_op}});

    equations
}