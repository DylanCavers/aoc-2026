use crate::util::read_input;
use std::collections::HashSet;


pub fn run() {
    let input = read_input(7);

    let teleporter = Teleporter::parse(&input);

    let answer1 = teleporter.split_beams();
    let answer2 = teleporter.split_timelines();

    println!("Day 1:");
    println!("  Part 1: {}", answer1);
    println!("  Part 2: {}", answer2);
}

struct Teleporter {
    manifold: Vec<Vec<char>>,
    rows: usize,
    cols: usize,
}

impl Teleporter {
    pub fn parse(input: &str) -> Self {
        let manifold: Vec<Vec<char>> = input.lines()
            .map(|line| line.chars().collect())
            .collect();

        let rows = manifold.len();
        let cols = manifold[0].len();

        Teleporter { manifold, rows, cols }
    }

    // simulate the beam splitting
    // return the number of splits
    pub fn split_beams(&self) -> usize {
        let mut splits = 0;

        let start_col = self.manifold[0]
            .iter()
            .position(|&c| c == 'S')
            .expect("No start position");

        let mut active: HashSet<usize> = HashSet::new();
        active.insert(start_col);

        for r in 1..self.rows {
            if active.is_empty() {
                break;
            }

            let mut next_active = HashSet::new();

            for &c in &active {
                match self.manifold[r][c] {
                    '.' => {
                        next_active.insert(c);
                    }
                    '^' => {
                        splits += 1;

                        if c > 0 {
                            next_active.insert(c - 1);
                        }
                        if c + 1 < self.cols {
                            next_active.insert(c + 1);
                        }
                    }
                    _ => {}
                }
            }

            active = next_active;
        }

        splits
    }

    // we keep track of the number of ways to reach every grid space
    // 
    pub fn split_timelines(&self) -> usize {
        let mut timelines = 0;

        let start_col = self.manifold[0]
            .iter()
            .position(|&c| c == 'S')
            .expect("No start position");

        let mut dp = vec![vec![0usize; self.cols]; self.rows];
        dp[0][start_col] = 1;

        for r in 0..self.rows {
            for c in 0..self.cols {
                let ways = dp[r][c];
                if ways == 0 {
                    continue;
                }

                if r+1 >= self.rows {
                    timelines += ways;
                    continue;
                }

                match self.manifold[r+1][c] {
                    '.' => {
                        dp[r+1][c] += ways;
                    }
                    '^' => {
                        if c == 0 || c + 1 >= self.cols {
                            timelines += ways;
                        } else {
                            dp[r+1][c-1] += ways;
                            dp[r+1][c+1] += ways;
                        }
                    }
                    _ => {}
                }
            }
    

        }

       timelines
    }
}