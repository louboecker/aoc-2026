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

    (square_counter, 0)
}

pub fn main() {
    let (part1, part2) = solve(INPUT);

    println!("Part 1: {:?}", part1);
    println!("Part 2: {:?}", part2);
}
