use crate::util::read_input;

pub fn run() {
    let input = read_input(12);

    let present_map = PresentMap::parse(&input);
    let answer = present_map.approximate();

    println!("Day 12:");
    println!("  Answer: {}", answer);
}


struct PresentMap {
    areas: String,
    units_per_present: Vec<usize>,
}

impl PresentMap {
    pub fn parse(input: &str) -> Self {
        let blocks: Vec<&str> = input.split("\n\n").collect();

        let presents: Vec<String> =
            blocks[..blocks.len() - 1]
                .iter()
                .map(|s| s.to_string())
                .collect();

        let areas = blocks[blocks.len() - 1].to_string();

        let units_per_present = presents
            .iter()
            .map(|p| p.bytes().filter(|b| *b == b'#').count())
            .collect();

        PresentMap { areas, units_per_present }
    }

    pub fn approximate(self) -> usize {
        let mut total = 0;

        for a in self.areas.lines() {
            let parts = a.split_ascii_whitespace().collect::<Vec<_>>();
            let (width, height) = parts[0].split_once('x').unwrap();
            let width = width.parse::<usize>().unwrap();
            let height = height[0..height.len() - 1].parse::<usize>().unwrap();

            let required_presents = parts[1..]
                .iter()
                .map(|p| p.parse::<usize>().unwrap())
                .collect::<Vec<_>>();

            let area = width * height;
            let mut required_area = 0;
            for (i, t) in required_presents.iter().enumerate() {
                required_area += t * self.units_per_present[i];
            }
            if required_area <= area {
                total += 1;
            }
        }

        total
    }
}