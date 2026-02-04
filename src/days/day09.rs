use crate::util::read_input;

use std::{collections::HashMap, hash::Hash, collections::VecDeque};

pub fn run() {
    let input = read_input(9);
    let mut tiles = parse_input(&input);

    let answer1 = part1(&tiles);

    println!("Day 1:");
    println!("  Part 1: {}", answer1);

    let answer2 = part2(&mut tiles);
    println!("  Part 2: {}", answer2);
}

fn part2(tiles: &mut Vec<Tile>) -> i64 {
    tiles.push(tiles[0]);

    if !is_clockwise(tiles) {
        tiles.reverse();
    }

    // compress x and y coordinates
    let compressed_x = compress(
        tiles.iter().map(|t| t.x).collect()
    );
    let compressed_y = compress(
        tiles.iter().map(|t| t.y).collect()
    );

    // convert tiles to (original tile, compressed tiles)
    let tiles = tiles
        .into_iter()
        .map(|t| {
            let compressed = get_compressed(&t, &compressed_x, &compressed_y);
            (t, compressed)
        })
        .collect::<Vec<_>>();

    let width = compressed_x.values().max().unwrap() + 1;
    let height = compressed_y.values().max().unwrap() + 1;

    let mut grid = vec![vec![0; width]; height];
    for c in tiles.windows(2) {
        let a = c[0].1;
        let b = c[1].1;
        if a.0 == b.0 {
            // vertical edge
            for cell in grid.iter_mut().take(a.1.max(b.1) + 1).skip(a.1.min(b.1)) {
                cell[a.0] = 1;
            }
        } else {
            // horizontal edge
            let minx = a.0.min(b.0);
            let maxx = a.0.max(b.0);
            grid[a.1][minx..=maxx].fill(1);
        }
    }

    // flood-fill everything inside the polygon
    for c in tiles.windows(2) {
        let a = c[0].1;
        let b = c[1].1;
        if a.0 == b.0 {
            // vertical edge
            if a.1 < b.1 {
                // down
                fill((a.0 - 1, a.1 + 1), &mut grid, width, height);
            } else {
                // up
                fill((a.0 + 1, a.1 - 1), &mut grid, width, height);
            }
        } else {
            // horizontal edge
            if a.0 < b.0 {
                // right
                fill((a.0 + 1, a.1 + 1), &mut grid, width, height);
            } else {
                // left
                fill((a.0 - 1, a.1 - 1), &mut grid, width, height);
            }
        }
    }

    // Compute prefix sums. At a given position (x,y), this gives us the
    // number of occupied cells in the rectangle [0,0,x,y].
    for y in 1..height {
        for x in 1..width {
            grid[y][x] += grid[y][x - 1] + grid[y - 1][x] - grid[y - 1][x - 1];
        }
    }

    // iterate over all possible rectangles
    let mut max2 = 0;
    for (i, a) in tiles.iter().enumerate() {
        for b in tiles.iter().skip(i + 1) {
            // compute area using original coordinates
            let area = (a.0.x.abs_diff(b.0.x) + 1) * (a.0.y.abs_diff(b.0.y) + 1);

            // part 2: check if the rectangle is completely inside the polygon
            // (only do this if necessary, i.e. if the area is larger than the
            // largest one already found)
            if area > max2 {
                let minx = a.1.0.min(b.1.0);
                let maxx = a.1.0.max(b.1.0);
                let miny = a.1.1.min(b.1.1);
                let maxy = a.1.1.max(b.1.1);

                // calculate how many occupied cells we expect
                let expected_area = ((maxx - minx + 1) * (maxy - miny + 1)) as i64;

                // get the number of actually occupied cells
                let prefix_area =
                    grid[maxy][maxx] as i64
                    - grid[miny - 1][maxx] as i64
                    - grid[maxy][minx - 1] as i64
                    + grid[miny - 1][minx - 1] as i64;

                if prefix_area == expected_area {
                    // the rectangle is completely inside the polygon
                    max2 = max2.max(area);
                }
            }
        }
    }

    max2 as i64
}


fn part1(tiles: &Vec<Tile>) -> i64 {
    // the tile locations define a polygon
    // when we eval a candidate rectangle, all 4 corners must be within this polygon
    // need a function to find this
    let area = |tile1: &Tile, tile2: &Tile| {
        let xd = (tile1.x - tile2.x).abs();
        let yd = (tile1.y - tile2.y).abs();

        (xd+1)*(yd+1)
    };

    let mut max: i64 = 0;

    for i in 0..tiles.len() {
        for j in 0..tiles.len() {
            let candidate: i64 = area(&tiles[i], &tiles[j]);
            if candidate > max {
                max = candidate;
            }
        }
    }

    max
}


#[derive(Copy, Clone, Debug)]
struct Tile {
    x: i64,
    y: i64,
}

fn parse_input(input: &str) -> Vec<Tile> {
    input.lines()
        .map( |line| {
            let mut coords = line.split(',');
            let x = coords.next().unwrap().trim().parse::<i64>().unwrap();
            let y = coords.next().unwrap().trim().parse::<i64>().unwrap();
            Tile { x, y }
        })
        .collect()
}

fn is_clockwise(coords: &Vec<Tile>) -> bool {
    coords
        .windows(2)
        .map(|c| (c[1].x as i64 - c[0].x as i64) * (c[1].y as i64 + c[0].y as i64))
        .sum::<i64>()
        < 0
}

fn compress<T: Ord + Copy + Hash>(mut orig: Vec<T>) -> HashMap<T, usize> {
    orig.sort_unstable();
    orig.dedup();

    let mut result = HashMap::new();
    let mut next = 1; // start at 1 for prefix sums

    for v in orig {
        result.insert(v, next);
        next += 1;
    }

    result
}


fn get_compressed(
    tile: &Tile,
    compressed_x: &HashMap<i64, usize>,
    compressed_y: &HashMap<i64, usize>,
) -> (usize, usize) {
    let x_key = tile.x;
    let y_key = tile.y;

    (
        *compressed_x.get(&x_key).unwrap(),
        *compressed_y.get(&y_key).unwrap(),
    )
}

const DIRS: [(i64, i64); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

fn fill(pos: (usize, usize), grid: &mut [Vec<u64>], width: usize, height: usize) {
    if grid[pos.1][pos.0] > 0 {
        // nothing to do
        return;
    }

    let mut queue = VecDeque::new();
    queue.push_back(pos);
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in DIRS {
            let nx = x as i64 + dx;
            let ny = y as i64 + dy;
            if nx >= 0
                && (nx as usize) < width
                && ny >= 0
                && (ny as usize) < height
                && grid[ny as usize][nx as usize] == 0
            {
                grid[ny as usize][nx as usize] = 1;
                queue.push_back((nx as usize, ny as usize));
            }
        }
    }
}