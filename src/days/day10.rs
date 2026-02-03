use std::usize;
use itertools::Itertools;

use rayon::prelude::*;

use crate::util::read_input;

pub fn run() {
    let input = read_input(10);

    let machines: Vec<Machine> = input
        .lines()
        .map(|line| Machine::parse(line))
        .collect();

    let answer1 = part1(&machines);
    let answer2 = part2(&machines);

    println!("Day 10:");
    println!("  Part 1: {}", answer1);
    println!("  Part 2: {}", answer2);
}

fn part1(machines: &Vec<Machine>) -> usize {
    /*
     * As buttons toggle, we only need to press a maximum of once
     * Then an xor of buttons will yield the result of pressing consecutive buttons
     * We consider all solutions (powerset), and take the minimum
     * Then simply sum them
     */
    machines.iter().map(|machine| {
        machine.buttons.iter()
            .powerset()
             .filter_map(|pressed| {
                    let buttons_on =
                        pressed.iter().fold(0u16, |acc, &n| acc ^ n);
                    (buttons_on == machine.lights).then(|| pressed.len())
                })
            .min()
            .unwrap()
    })
        .sum::<usize>()
}

fn part2(machines: &Vec<Machine>) -> usize {
    /*
    Please ignore part 2
    its a mess
     */
    let mut total = 0;
    for m in machines {
        total += part2dfs(
            &m.target_joltage,
            (1 << m.buttons.len()) - 1 as u32,
            &m.buttons_raw,
        );
    }
    total
}

fn part2dfs(joltage: &Vec<usize>, available_buttons_mask: u32, buttons: &[Vec<usize>]) -> usize {
    if joltage.iter().all(|j| *j == 0) {
        return 0;
    }

    // Important optimization: Find the joltage value with the lowest number of
    // combinations of buttons to try. This allows us to prune branches as early
    // as possible.
    // Second optimization (not so important, but still quite good): If multiple
    // joltage values are affected by the same number of buttons, select the
    // highest value
    let (mini, &min) = joltage
        .iter()
        .enumerate()
        .filter(|&(_, &v)| v > 0)
        .min_by_key(|&(i, &v)| {
            (
                // lowest number of buttons
                count_affected_buttons(i, buttons, available_buttons_mask),
                // highest joltage value (negative because we're using `min_by_key`)
                -(v as isize),
            )
        })
        .unwrap();

    // get the buttons that affect the joltage value at position `mini`
    let mut matching_buttons = Vec::new();
    let mut km = available_buttons_mask;
    while km > 0 {
        // select LSB and reset it
        let k = km.trailing_zeros() as usize;
        km &= km - 1;

        if buttons[k].contains(&mini) {
            matching_buttons.push((k, &buttons[k]));
        }
    }

    // optimization: determine how many times we can press each button at most
    // so that the values it affects are not exceeded
    let mut maxima = vec![0; matching_buttons.len()];
    for (i, &(_, b)) in matching_buttons.iter().enumerate() {
        let mut min = usize::MAX;
        for &j in b {
            min = min.min(joltage[j]);
        }
        maxima[i] = min;
    }

    if !matching_buttons.is_empty() {
        // create new mask so only those buttons remain that do not affect the
        // joltage value at position `mini`
        let mut new_mask = available_buttons_mask;
        for (i, _) in &matching_buttons {
            new_mask &= !(1 << i);
        }

        // try all combinations of matching buttons
        let Some(ci) = CombinationsIterator::new(matching_buttons.len(), min, maxima) else {
            return usize::MAX;
        };

        if let Some(r) = ci
            .par_bridge()
            .filter_map(|counts| {
                // count down joltage values and make sure we don't press a button
                // too often (i.e. that the number of button presses is not higher
                // than any of the values to decrease)
                let mut new_joltage = joltage.clone();
                for (bi, &cnt) in counts.iter().enumerate() {
                    if cnt == 0 {
                        continue;
                    }
                    for &j in matching_buttons[bi].1 {
                        if new_joltage[j] >= cnt {
                            new_joltage[j] -= cnt;
                        } else {
                            return None;
                        }
                    }
                }

                // recurse with decreased joltage values and with remaining buttons
                let r = part2dfs(&new_joltage, new_mask, &buttons);
                if r != usize::MAX { Some(min + r) } else { None }
            })
            .min()
        {
            return r;
        }
    }

    usize::MAX
}

struct Machine {
    lights: u16,
    buttons: Vec<u16>,
    target_joltage: Vec<usize>,
    buttons_raw: Vec<Vec<usize>>,
}

impl Machine {
    pub fn parse(input: &str) -> Self {
        let sections = input.split_ascii_whitespace().collect::<Vec<_>>();

        let lights = sections[0].trim_matches(&['[', ']'])
            .bytes()
            .rev()
            .fold(0, |acc, b| acc << 1 | (b == b'#') as u16);

        let buttons = sections[1..sections.len()-1]
            .iter()
            .map(|&s| {
                s.trim_matches(&['(', ')'])
                    .split(',')
                    .map(|s| s.parse::<u8>().unwrap())
                    .fold(0u16, |acc, n| acc ^ (1 << n))
            })
            .collect();
    
        let target_joltage = sections[sections.len() - 1][1..sections[sections.len() - 1].len() - 1]
                .split(',')
                .map(|v| v.parse::<usize>().unwrap())
                .collect::<Vec<_>>();

        let buttons_raw = sections[1..sections.len() - 1]
                .iter()
                .map(|b| {
                    b[1..b.len() - 1]
                        .split(',')
                        .map(|v| v.parse::<usize>().unwrap())
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>();

        Machine { lights, buttons, target_joltage, buttons_raw }
    }
}


fn combinations_next(combinations: &mut [usize], maxima: &[usize]) -> bool {
    let mut i = combinations.iter().rposition(|&v| v != 0).unwrap();
    let mut to_distribute = 0;
    loop {
        if i == 0 {
            return false;
        }
        to_distribute += combinations[i] - 1;
        combinations[i - 1] += 1;
        combinations[i] = 0;
        i -= 1;
        if combinations[i] <= maxima[i] {
            break;
        }
    }
    combinations_distribute(combinations, maxima, to_distribute)
}

/// Count how many buttons affect the joltage value at position `i`
fn count_affected_buttons(i: usize, buttons: &[Vec<usize>], available_buttons_mask: u32) -> usize {
    let mut result = 0;
    let mut km = available_buttons_mask;
    while km > 0 {
        // select LSB and reset it
        let k = km.trailing_zeros() as usize;
        km &= km - 1;

        if buttons[k].contains(&i) {
            result += 1;
        }
    }
    result
}

struct CombinationsIterator {
    maxima: Vec<usize>,
    combinations: Vec<usize>,
}

impl CombinationsIterator {
    fn new(m: usize, n: usize, maxima: Vec<usize>) -> Option<Self> {
        let mut combinations = vec![0; m];
        if !combinations_distribute(&mut combinations, &maxima, n) {
            None
        } else {
            Some(Self {
                maxima,
                combinations,
            })
        }
    }
}

impl Iterator for CombinationsIterator {
    type Item = Vec<usize>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.combinations.is_empty() {
            return None;
        }
        let r = self.combinations.clone();
        if !combinations_next(&mut self.combinations, &self.maxima) {
            self.combinations.clear();
        }
        Some(r)
    }
}

fn combinations_distribute(combinations: &mut [usize], maxima: &[usize], mut n: usize) -> bool {
    assert!(!combinations.is_empty());
    let mut i = combinations.len() - 1;
    while n > 0 {
        let d = n.min(maxima[i] - combinations[i]);
        n -= d;
        combinations[i] += d;
        if i == 0 {
            break;
        }
        i -= 1;
    }
    n == 0
}
