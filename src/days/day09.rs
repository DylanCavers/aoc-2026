use crate::util::read_input;

pub fn run() {
    let input = read_input(9);
    let tiles = parse_input(&input);

    let answer1 = part1(&tiles);
    let answer2 = part2(&tiles);

    println!("Day 1:");
    println!("  Part 1: {}", answer1);
    println!("  Part 2: {}", answer2);
}

fn part2(tiles: &Vec<Tile>) -> f64 {
    let area = |tile1: &Tile, tile2: &Tile| {
        let xd = (tile1.x - tile2.x).abs();
        let yd = (tile1.y - tile2.y).abs();
        
        let effective;

        // check both these corners are valid
        if false {
            effective = (xd + 1.0) * (yd + 1.0);
        } else {
            effective = 0.0;
        }

        effective
    };

    let mut max: f64 = 0.0;

    for i in 0..tiles.len() {
        for j in 0..tiles.len() {
            let candidate: f64 = area(&tiles[i], &tiles[j]);
            if candidate > max {
                max = candidate;
            }
        }
    }

    max
}


fn part1(tiles: &Vec<Tile>) -> f64 {
    // the tile locations define a polygon
    // when we eval a candidate rectangle, all 4 corners must be within this polygon
    // need a function to find this
    let area = |tile1: &Tile, tile2: &Tile| {
        let xd = (tile1.x - tile2.x).abs();
        let yd = (tile1.y - tile2.y).abs();

        (xd+1.0)*(yd+1.0)
    };

    let mut max: f64 = 0.0;

    for i in 0..tiles.len() {
        for j in 0..tiles.len() {
            let candidate: f64 = area(&tiles[i], &tiles[j]);
            if candidate > max {
                max = candidate;
            }
        }
    }

    max
}


#[derive(Copy, Clone, Debug)]
struct Tile {
    x: f64,
    y: f64,
}

fn parse_input(input: &str) -> Vec<Tile> {
    input.lines()
        .map( |line| {
            let mut coords = line.split(',');
            let x = coords.next().unwrap().trim().parse::<f64>().unwrap();
            let y = coords.next().unwrap().trim().parse::<f64>().unwrap();
            Tile { x, y }
        })
        .collect()
}