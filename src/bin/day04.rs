pub const INPUT: &str = include_str!("../../input/day04.txt");

pub fn solve(input: &str) -> (usize, usize) {
    let barcodes = input.lines().map(|line| {
        line.chars()
            .map(|char| {
                if char == '?' {
                    BarcodeColor::Any
                } else {
                    BarcodeColor::Real(char)
                }
            })
            .collect::<Vec<_>>()
    });

    let part1 = barcodes.clone().map(|barcode| shortest_generating_pattern(&barcode).len());

    let part2 = shortest_generating_pattern(&barcodes.flatten().collect::<Vec<_>>()).len();

    (part1.sum(), part2)
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum BarcodeColor {
    Real(char),
    Any,
}

fn shortest_generating_pattern(vec: &[BarcodeColor]) -> Vec<BarcodeColor> {
    'length_loop: for len in 1..=vec.len() {
        let mut pattern = vec![BarcodeColor::Any; len];

        for (i, &color) in vec.iter().enumerate() {
            if let BarcodeColor::Real(c) = color {
                let slot = i % len;
                match pattern[slot] {
                    BarcodeColor::Any => pattern[slot] = BarcodeColor::Real(c),
                    BarcodeColor::Real(existing) if existing != c => continue 'length_loop,
                    BarcodeColor::Real(_) => {}
                }
            }
        }

        return pattern;
    }
    vec.to_vec()
}

pub fn main() {
    let (part1, part2) = solve(INPUT);

    println!("Part 1: {:?}", part1);
    println!("Part 2: {:?}", part2);
}
