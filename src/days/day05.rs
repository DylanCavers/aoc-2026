use crate::util::read_input;

pub fn run() {
    let input = read_input(5);
    let (ranges, ids) = parse_input(&input);

    let answer1 = part1(&ranges, &ids);
    let answer2 = part2(&ranges);

    println!("Day 1:");
    println!("  Part 1: {}", answer1);
    println!("  Part 2: {}", answer2);
}

fn part1(ranges: &Vec<IDRange>, ids: &Vec<i64>) -> usize {
    ids.iter()
        .filter(|id| ranges.iter().any(|r| **id >= r.start && **id <= r.end))
        .count()
}

fn part2(ranges: &Vec<IDRange>) -> usize {
    let mut sorted = ranges.clone();
    sorted.sort_by_key(|r| r.start);

    let mut merged = Vec::new();
    let mut current = sorted[0].clone();

    for r in sorted.into_iter().skip(1) {
        if r.start <= current.end + 1 {
            current.end = current.end.max(r.end);
        } else {
            merged.push(current);
            current = r;
        }
    }
    merged.push(current);

    merged
        .iter()
        .map(|r| (r.end - r.start + 1) as usize)
        .sum()
}

#[derive(Clone, Debug)]
struct IDRange {
    start: i64,
    end: i64,
}

fn parse_input(input: &str) -> (Vec<IDRange>, Vec<i64>) {
    let mut sections = input.split("\n\n");

    let ranges_section = sections.next().unwrap_or("");
    let ints_section = sections.next().unwrap_or("");

    let ranges = ranges_section
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let mut parts = line.split('-');
            let start = parts.next().unwrap().trim().parse::<i64>().unwrap();
            let end = parts.next().unwrap().trim().parse::<i64>().unwrap();
            IDRange { start, end }
        })
        .collect::<Vec<_>>();

    let ints = ints_section
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| line.trim().parse::<i64>().unwrap())
        .collect::<Vec<_>>();

    (ranges, ints)
}