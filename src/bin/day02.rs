pub const INPUT: &str = include_str!("../../input/day02.txt");

const SEQUENCE: &str = "roygbv";

pub fn solve(input: &str) -> (usize, usize) {
    let part1 = walk(input.chars().collect());

    let mut sorted = input.chars().collect::<Vec<char>>();

    sorted.sort_unstable_by(|a, b| {
        if *a == *b {
            std::cmp::Ordering::Equal
        } else if *a == 'r' {
            std::cmp::Ordering::Less
        } else if *b == 'r' {
            std::cmp::Ordering::Greater
        } else {
            SEQUENCE
                .chars()
                .position(|c| c == *b)
                .unwrap()
                .cmp(&SEQUENCE.chars().position(|c| c == *a).unwrap())
        }
    });

    let part2 = walk(sorted);

    (part1, part2)
}

fn walk(input: Vec<char>) -> usize {
    let mut distance: usize = 0;

    for char in input {
        let step_distance = distance % SEQUENCE.len();

        let next = SEQUENCE.chars().position(|c| c == char).unwrap();

        if next <= step_distance {
            let current_remaining = SEQUENCE.len() - step_distance;

            distance += current_remaining + next;
        } else {
            distance += next - step_distance;
        }
    }

    distance
}

pub fn main() {
    let (part1, part2) = solve(INPUT);

    println!("Part 1: {:?}", part1);
    println!("Part 2: {:?}", part2);
}
