use std::fs;
use std::collections::HashMap;

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("couldnt read it");
    part1(&input);
    part2(&input);
}

fn part2(input: &str) {
        let mut list = Vec::new();
    let mut map: HashMap<i64, usize> = HashMap::new();

    for line in input.lines() {
        let num: i64 = line.trim().parse().expect("not a valid int");
        // numbers.push(num);
        *map.entry(num).or_insert(0) += 1;
    }
    for (&id, &count) in &map {
        list.push((count, id));
    }
    list.sort();
    // println!("{:#?}", map);
    let res = list[0].1 * list[1].1 * list[2].1;
    println!("Part 2: {}", res);
}

fn part1(input: &str) {
    let mut list = Vec::new();
    let mut map: HashMap<i64, usize> = HashMap::new();

    for line in input.lines() {
        let num: i64 = line.trim().parse().expect("not a valid int");
        // numbers.push(num);
        *map.entry(num).or_insert(0) += 1;
    }
    for (&id, &count) in &map {
        list.push((count, id));
    }
    list.sort();
    list.reverse();
    // println!("{:#?}", map);
    let res = list[0].1 * list[1].1 * list[2].1;
    println!("Part 1: {}", res);
    
}