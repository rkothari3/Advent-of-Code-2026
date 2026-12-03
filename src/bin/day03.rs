use std::fs;

fn main() {
    let input = fs::read_to_string("inputs/day03.txt").expect("couldnt read it");
    part1(&input);
    part2(&input);
}

fn part1(input: &str) {
    let grid: Vec<&[u8]> = input.lines().map(|line| line.trim().as_bytes()).collect();
    let rows = grid.len();
    let cols = grid[0].len();
    let tree = |r: usize, c: usize| grid[r][c] == b'#';
    let mut total = 0u64;

    for r in 0..rows {
        for c in 0..cols {
            for s in 1..(rows - r).min(cols - c) {
                if tree(r, c) && tree(r, c + s) && tree(r + s, c) && tree(r + s, c + s) {
                    total += 1;
                }
            }
        }
    }
    println!("Part 1: {}", total);
}

fn part2(input: &str) {
    let grid: Vec<&[u8]> = input.lines().map(|line| line.trim().as_bytes()).collect();
    let mut trees: Vec<(i32, i32)> = Vec::new();
    for (r, row) in grid.iter().enumerate() {
        for (c, &cell) in row.iter().enumerate() {
            if cell == b'#' {
                trees.push((r as i32, c as i32));
            }
        }
    }

    let tree = |r: i32, c: i32| {
        r >= 0 && c >= 0 && grid.get(r as usize).and_then(|row| row.get(c as usize)) == Some(&b'#')
    };
    let mut total = 0u64;

    for &(r1, c1) in &trees {
        for &(r2, c2) in &trees {
            let (dr, dc) = (r2 - r1, c2 - c1);
            if (dr, dc) != (0, 0) && tree(r1 - dc, c1 + dr) && tree(r2 - dc, c2 + dr) {
                total += 1;
            }
        }
    }
    println!("Part 2: {}", total / 4);
}
