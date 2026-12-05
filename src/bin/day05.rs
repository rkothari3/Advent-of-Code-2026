use std::fs;
use std::collections::HashSet;

fn main() {
    let input = fs::read_to_string("inputs/day05.txt").expect("couldnt read it");
    part1(&input);
    part2(&input);
}

fn part1(input: &str) {
    let buttons: Vec<&str> = input.split_whitespace().map(|b| b.trim_matches(['[', ']'])).collect();
    let mut seen = HashSet::from([0u64]);

    for _ in 0..3 {
        for num in seen.clone() {
            for button in &buttons {
                seen.insert(press(num, button));
            }
        }
    }
    println!("Part 1: {}", seen.iter().sum::<u64>());
}

fn part2(input: &str) {
    let buttons: Vec<&str> = input.split_whitespace().map(|b| b.trim_matches(['[', ']'])).collect();
    let mut seen = HashSet::from([0u64]);
    let mut stack = vec![0u64];

    while let Some(num) = stack.pop() {
        for button in &buttons {
            let next = press(num, button);
            if next <= 9999 && seen.insert(next) {
                stack.push(next);
            }
        }
    }
    println!("Part 2: {}", seen.iter().sum::<u64>());
}

fn press(num: u64, button: &str) -> u64 {
    let parse = |s: &str| s.parse::<u64>().expect("not a valid int");
    if button == "oct" {
        parse(&format!("{:o}", num))
    } else if button == "bksp" {
        num / 10
    } else if let Some(a) = button.strip_prefix('*') {
        num * parse(a)
    } else if let Some(a) = button.strip_prefix('/') {
        num / parse(a)
    } else if let Some((a, b)) = button.split_once("->") {
        parse(&num.to_string().replace(a, b))
    } else {
        parse(&format!("{}{}", num, button))
    }
}
