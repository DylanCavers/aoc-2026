use std::collections::{BTreeMap, HashMap};
use disjoint::DisjointSetVec;
use itertools::Itertools;

use crate::util::read_input;

pub fn run() {
    let input = read_input(8);
    let boxes = parse_input(&input);
    let mut distances = Distances::parse(&boxes);

    let answer1 = part1(&boxes, &mut distances);
    let answer2 = part2(&boxes);

    println!("Day 1:");
     println!("  Part 1: {}", answer1);
    println!("  Part 2: {}", answer2);
}

fn part1(boxes: &Vec<Box>, distances: &mut Distances) -> u64
 {
    let mut verticies: DisjointSetVec<Box> = DisjointSetVec::from(boxes.clone());

    for _i in 0..1000 {
        let ((x, y), _) = distances.get_minimum();
        distances.grid[x][y] = 0.0;

        verticies.join(x, y);
    }

    let mut set_sizes: HashMap<usize, u64> = HashMap::new();
    for i in 0..verticies.len() {
        let root = verticies.root_of(i);
        *set_sizes.entry(root).or_insert(0) += 1;
    }

    set_sizes
        .iter()
        .sorted_by(|a, b| Ord::cmp(&b.1, &a.1))
        .take(3)
        .map(|(_, count)| count)
        .product()
}

fn part2(boxes: &Vec<Box>) -> u64
 {
    let mut verticies: DisjointSetVec<Box> = DisjointSetVec::from(boxes.clone());

    let distance = |box1: &Box, box2: &Box| {
        box1.x.abs_diff(box2.x).pow(2)
            + box1.y.abs_diff(box2.y).pow(2)
            + box1.z.abs_diff(box2.z).pow(2)
    };

    let mut distances: BTreeMap<u64, (usize, usize)> = BTreeMap::new();

    for (i, box1) in boxes.iter().enumerate() {
        for (j, box2) in boxes.iter().enumerate() {
            if i == j {
                continue;
            }
            let box_distance: u64 = distance(box1, box2) as u64;
            distances.entry(box_distance).or_insert((i, j));
        }
    }

    let mut joined: [(usize, usize); 1] = [(0, 1)];

    for (_, (i, j)) in distances.iter() {
        if verticies.join(*i, *j) {
            joined[0] = (*i, *j);
        }
    }

    boxes[joined[0].0].x * boxes[joined[0].1].x
}

#[derive(Debug, Clone, Copy, Ord, PartialEq, Eq, PartialOrd)]
struct Box {
    x: u64,
    y: u64,
    z: u64,
}

#[derive(Debug, Clone)]
struct Distances {
    grid: Vec<Vec<f64>>,
    n: usize,
}

impl Distances {
    pub fn parse(boxes: &Vec<Box>) -> Self {
        let mut grid = vec![vec![0f64; boxes.len()]; boxes.len()];
        let n = boxes.len();

        for i in 0..n {
            for j in i..n {
                if i == j {
                    grid[i][j] = 0.0;
                } else {
                    let distance = Distances::get_distance(&boxes[i], &boxes[j]);
                    grid[i][j] = distance;
                    grid[j][i] = distance;
                }
            }
        }

        Distances { grid, n }
    }

    fn get_distance(a: &Box, b: &Box) -> f64 {
        let x_diff: f64 = a.x.abs_diff(b.x) as f64;
        let y_diff: f64 = a.y.abs_diff(b.y) as f64;
        let z_diff: f64 = a.z.abs_diff(b.z) as f64;

        let total = x_diff.powf(2.0) + y_diff.powf(2.0) + z_diff.powf(2.0);

        total
    }

    fn get_minimum(&self) -> ((usize, usize), f64) {
        let mut minimum: f64 = self.grid[0][1];
        let mut coords: (usize, usize) = (0, 1); 


        for i in 0..self.n {
            for j in i..self.n {
                if self.grid[i][j] < minimum && self.grid[i][j] != 0.0 {
                    minimum = self.grid[i][j].clone();
                    coords = (i, j);
                }
            }
        }

        (coords, minimum)
    }
}

fn parse_input(input: &str) -> Vec<Box> {
    input.lines()
        .map(|line| {
            let mut coords = line.split(',');
            let x = coords.next().unwrap().trim().parse::<u64>().unwrap();
            let y = coords.next().unwrap().trim().parse::<u64>().unwrap();
            let z = coords.next().unwrap().trim().parse::<u64>().unwrap();
            Box { x, y, z }
        })
        .collect::<Vec<_>>()
}