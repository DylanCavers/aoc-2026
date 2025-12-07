use crate::util::read_input;

pub fn run() {
    let input = read_input(4);
    let mut grid = Grid::parse(&input);

    let answer1 = part1(&grid);
    let answer2 = part2(&mut grid);

    println!("Day 1:");
    println!("  Part 1: {}", answer1);
    println!("  Part 2: {}", answer2);
}

fn part1(grid: &Grid) -> i64 {
    grid.count_sparse_at()
}

fn part2(grid: &mut Grid) -> i64 {
    let mut total = 0;
    
    while true {
        let removed = grid.remove_round();
        if removed == 0 {
            return total
        } else {
            total += removed
        }
    }

    total
}

struct Coord {
    r: usize,
    c: usize,
}

struct Grid {
    cells: Vec<Vec<char>>,
    rows: usize,
    cols: usize,
}

impl Grid {
    pub fn parse(input: &str) -> Self {
        let cells: Vec<Vec<char>> = input
            .lines()
            .map(|line| line.chars().collect())
            .collect();
        
        let rows = cells.len();
        let cols = cells[0].len();

        Grid { cells, rows, cols }
    }

    pub fn count_sparse_at(&self) -> i64 {
        let mut count = 0;

        for r in 0..self.rows {
            for c in 0..self.cols {
                if self.cells[r][c] == '@' {
                    let adjacent = self.count_adjacent(r, c);
                    if adjacent < 4 {
                        count += 1;
                    }
                }
            }
        }

        count
    }

    pub fn remove_round(&mut self) -> i64 {
        let mut removed_count = 0;
        let mut removed = Vec::with_capacity(self.rows * self.cols);

        for r in 0..self.rows {
            for c in 0..self.cols {
                if self.cells[r][c] == '@' {
                    let adjacent = self.count_adjacent(r, c);
                    if adjacent < 4 {
                        removed_count += 1;
                        removed.push(
                            Coord { r, c }
                        )
                    }
                }
            }
        }

        for roll in removed {
            self.cells[roll.r][roll.c] = '.';
        }

        removed_count
    }

    fn count_adjacent(&self, r: usize, c: usize) -> i64 {
        let dirs: &[(isize, isize)] = &[
            (-1, -1), (-1, 0), (-1, 1),
            ( 0, -1),          ( 0, 1),
            ( 1, -1), ( 1, 0), ( 1, 1),
        ];

        let mut adjacent = 0;

        for (dr, dc) in dirs {
            let nr = r as isize + dr;
            let nc = c as isize + dc;

            if nr >= 0 && nr < self.rows as isize &&
               nc >= 0 && nc < self.cols as isize &&
               self.cells[nr as usize][nc as usize] == '@' 
            {
                adjacent += 1;
            }
        }

        adjacent
    }
}