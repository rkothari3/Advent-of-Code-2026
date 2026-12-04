use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day04.txt").expect("couldnt read it");
    part1(&input);
    part2(&input);
}

fn part1(input: &str) {
    let mut total = 0;
    for line in input.lines() {
        let code = line.trim().as_bytes();
        total += (1..=code.len()).find(|&p| fits(code, p)).unwrap_or(0);
    }
    println!("Part 1: {}", total);
}

fn part2(input: &str) {
    let code: String = input.lines().map(|line| line.trim()).collect();
    let code = code.as_bytes();
    let res = (1..=code.len()).find(|&p| fits(code, p)).unwrap_or(0);
    println!("Part 2: {}", res);
}

fn fits(code: &[u8], p: usize) -> bool {
    let mut pattern = vec![b'?'; p];
    for (i, &c) in code.iter().enumerate() {
        if c == b'?' {
            continue;
        }
        if pattern[i % p] != b'?' && pattern[i % p] != c {
            return false;
        }
        pattern[i % p] = c;
    }
    true
}
