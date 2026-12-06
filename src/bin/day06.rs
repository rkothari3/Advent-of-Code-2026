use std::collections::{HashMap, VecDeque};
use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day06.txt").expect("couldnt read it");
    part1(&input);
    part2(&input);
}

fn parse(input: &str) -> HashMap<u32, Vec<u32>> {
    let mut graph: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in input.lines() {
        let (id, rest) = line.trim().split_once('-').expect("bad line");
        let id: u32 = id.parse().expect("not a valid int");
        for other in rest.split(',') {
            let other: u32 = other.parse().expect("not a valid int");
            graph.entry(id).or_default().push(other);
            graph.entry(other).or_default().push(id);
        }
    }
    graph
}

fn distances(graph: &HashMap<u32, Vec<u32>>, start: u32) -> HashMap<u32, i32> {
    let mut dist = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(node) = queue.pop_front() {
        for &next in &graph[&node] {
            if !dist.contains_key(&next) {
                dist.insert(next, dist[&node] + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

fn part1(input: &str) {
    let graph = parse(input);
    let middle = graph
        .keys()
        .min_by_key(|&&start| distances(&graph, start).values().max().copied())
        .unwrap();
    println!("Part 1: {}", middle);
}

fn part2(input: &str) {
    let graph = parse(input);
    let side = (graph.len() as f64).sqrt() as i32;
    let n = side - 1;

    let corners: Vec<u32> = graph.iter().filter(|(_, v)| v.len() == 2).map(|(&k, _)| k).collect();
    let da = distances(&graph, corners[0]);
    let other = *corners.iter().find(|&&c| da[&c] == n).unwrap();
    let db = distances(&graph, other);
    let coord = |id: u32| {
        let y = (da[&id] + db[&id] - n) / 2;
        (da[&id] - y, y)
    };

    let targets = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    for k in 0..8 {
        let flip = |id: u32| {
            let (x, y) = coord(id);
            let (x, y) = if k & 1 == 1 { (y, x) } else { (x, y) };
            (if k & 2 == 2 { -x } else { x }, if k & 4 == 4 { -y } else { y })
        };
        let (id, (tx, ty)) = targets[0];
        let (fx, fy) = flip(id);
        let (dx, dy) = (tx - fx, ty - fy);
        if targets.iter().all(|&(id, (tx, ty))| (flip(id).0 + dx, flip(id).1 + dy) == (tx, ty)) {
            let (x, y) = flip(2026);
            println!("Part 2: {},{}", x + dx, y + dy);
        }
    }
}
