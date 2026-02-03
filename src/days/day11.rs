use crate::util::read_input;

pub fn run() {
    let input = read_input(11);

    let network = Network::parse(&input);

    let answer1 = part1(&network);
    let answer2 = part2(&network);

    println!("Day 11:");
    println!("  Part 1: {}", answer1);
    println!("  Part 2: {}", answer2);
}

fn part1(network: &Network) -> usize {
    count(network.you, network.out, &network.edges, &mut vec![u64::MAX; network.max_len]) as usize
}

fn part2(network: &Network) -> u64 {
    let svr_to_fft = count(network.svr, network.fft, &network.edges, &mut vec![u64::MAX; network.max_len]);
    let fft_to_dac = count(network.fft, network.dac, &network.edges, &mut vec![u64::MAX; network.max_len]);
    let dac_to_out = count(network.dac, network.out, &network.edges, &mut vec![u64::MAX; network.max_len]);

    let svr_to_dac = count(network.svr, network.dac, &network.edges, &mut vec![u64::MAX; network.max_len]);
    let dac_to_fft = count(network.dac, network.fft, &network.edges, &mut vec![u64::MAX; network.max_len]);
    let fft_to_out = count(network.fft, network.out, &network.edges, &mut vec![u64::MAX; network.max_len]);

    svr_to_fft * fft_to_dac * dac_to_out + svr_to_dac * dac_to_fft * fft_to_out
}

struct Network {
    you: usize,
    out: usize,
    svr: usize,
    fft: usize,
    dac: usize,
    edges: Vec<Vec<usize>>,
    max_len: usize,
}

impl Network {
    pub fn parse(input: &str) -> Self {
        let you = Self::index("you");
        let out = Self::index("out");
        let svr = Self::index("svr");
        let fft = Self::index("fft");
        let dac = Self::index("dac");

        let max_len = 26*26*26;

        let mut edges = vec![Vec::new(); max_len];
        for l in input.lines() {
            let (from, to) = l.split_once(": ").unwrap();
            for t in to.split_ascii_whitespace() {
                edges[Self::index(from)].push(Self::index(t));
            }
        }

        Network { you, out, svr, fft, dac, edges, max_len }
    }

    fn index(node: &str) -> usize {
        let bytes = node.as_bytes();
        (bytes[0]-b'a') as usize * 26 * 26
            + (bytes[1] - b'a') as usize * 26
            + (bytes[2] - b'a') as usize
    }
}

fn count(pos: usize, end: usize, edges: &Vec<Vec<usize>>, cache: &mut Vec<u64>) -> u64 {
    if pos == end {
        return 1;
    }
    let c = cache[pos];
    if c != u64::MAX {
        return c;
    }

    let mut result = 0;
    for n in &edges[pos] {
        result += count(*n, end, edges, cache);
    }

    cache[pos] = result;

    result
}