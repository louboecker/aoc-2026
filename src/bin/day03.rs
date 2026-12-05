pub const INPUT: &str = include_str!("../../input/day03.txt");

pub fn solve(input: &str) -> (u64, u64) {
    let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let mut square_counter = 0;

    for (y, line) in grid.iter().enumerate() {
        for (x, char) in line.iter().enumerate() {
            if *char != '#' {
                continue;
            }
            for (x2, char2) in line.iter().enumerate().skip(x + 1) {
                if *char2 != '#' {
                    continue;
                }

                let distance = x2 - x;

                if y + distance >= grid.len() {
                    continue;
                };
                if grid[y + distance][x] == '#' && grid[y + distance][x2] == '#' {
                    square_counter += 1;
                }
            }
        }
    }

    let mut rotated_squares = 0;

    let vectors = grid
        .iter()
        .enumerate()
        .map(|(y, line)| {
            line.iter()
                .enumerate()
                .map(move |(x, char)| (char, x as isize, y as isize))
        })
        .flatten()
        .filter(|(char, _, _)| **char == '#')
        .map(|(_, x, y)| (x, y))
        .collect::<Vec<_>>();

    let n = vectors.len();
    println!("found {} vectors", n);

    for i in 0..n {
        for j in (i + 1)..n {
            let p1 = &vectors[i];
            let p2 = &vectors[j];

            let delta_x = p2.0 - p1.0;
            let delta_y = p2.1 - p1.1;

            let p3 = (p2.0 + delta_y, p2.1 - delta_x);
            let p4 = (p1.0 + delta_y, p1.1 - delta_x);

            if vectors[i..].contains(&p3) && vectors[i..].contains(&p4) {
                rotated_squares += 1;
            } 
        }
    }

    (square_counter, rotated_squares)
}

pub fn main() {
    let (part1, part2) = solve(INPUT);

    println!("Part 1: {:?}", part1);
    println!("Part 2: {:?}", part2);
}
