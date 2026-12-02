use std::fs;
use std::collections::HashMap;

fn main() {
    let input = fs::read_to_string("inputs/day02.txt").expect("couldnt read it");
    part1(&input);
    part2(&input);
}

fn part1(input: &str) {
    let mut curr: i32 = 0;
    let mut total_distance = 0;
    let weights = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)
    ]);
    for c in input.chars() {
        let target = weights[&c];
        let mut step = (target - curr).rem_euclid(6);
        if step == 0 {
            step = 6;
        }
        total_distance += step;
        curr = target;
    }
    println!("{}", total_distance);
}

fn part2(input: &str) {
    
    let mut counts = [0usize; 6];
    for c in input.chars() {
        let idx = "roygbv".find(c).expect("not a valid color");
        counts[idx] += 1;
    }

    let mut curr: i32 = 0;
    let mut total_distance = 0;
    let n: usize = counts.iter().sum();
    
    for _ in 0..n {
        let mut best_color = 0;
        let mut best_dist = 0;
        for color in 0..6 {
            if counts[color] == 0 {
                continue;
            }
            let mut dist = (color as i32 - curr).rem_euclid(6);
            if dist == 0 {
                dist = 6;
            }
            if dist > best_dist {
                best_dist = dist;
                best_color = color;
            }
        }
        counts[best_color] -= 1;
        total_distance += best_dist;
        curr = best_color as i32;
    }
    println!("{}", total_distance);
}
