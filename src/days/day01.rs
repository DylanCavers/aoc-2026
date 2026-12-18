use std::{cmp::Ordering, collections::HashMap};
use crate::util::read_input;

pub fn run() {
    let input = read_input(1);
    let nums = parse_moves(&input);

    let answer1 = part1(&nums);
    let answer2 = part2(&nums);

    println!("Day 1:");
    println!("  Part 1: {}", answer1);
    println!("  Part 2: {}", answer2);
}

fn part1(nums: &Vec<i32>) -> i32 {
    compute(nums, |a, b| b.1.cmp(a.1))
}

fn part2(nums: &Vec<i32>) -> i32 {
    compute(nums, |a, b| a.1.cmp(b.1))
}

fn compute<F>(nums: &[i32], comparator: F) -> i32 
where
    F: FnMut(&(&i32, &i32), &(&i32, &i32)) -> Ordering,
{
    let mut map: HashMap<i32, i32>= HashMap::new();

    // build hashmap
    for n in nums {
        map
            .entry(*n)
            .and_modify(|x| { *x += 1 })
            .or_insert(1);
    }

    // sort
    let mut top_ids: Vec<_> = map.iter().collect();
    top_ids.sort_unstable_by(comparator);
    
    // get top3 and multiply
    top_ids
        .into_iter()
        .take(3)
        .map(|(&id, _count)| id)
        .product()
}


fn parse_moves(input: &str) -> Vec<i32> {
    input
        .lines()
        .map(|line| {
            line.trim().parse::<i32>().expect("not an integer")
        })
        .collect()
}