use std::collections::HashSet;

use crate::puzzle::Puzzle;

pub struct Day03 {
    pins: HashSet<(i64, i64)>,
    size: i64,
}

impl Puzzle for Day03 {
    type Output = i64;

    fn parse(input: &str) -> Option<Self> {
        let mut pins = HashSet::new();
        let mut size = 0;

        for (y, line) in input.lines().enumerate() {
            for (x, c) in line.chars().enumerate() {
                if c == '#' {
                    pins.insert((x as i64, y as i64));
                }

                size = size.max(x + 1).max(y + 1);
            }
        }

        Some(Day03 {
            pins,
            size: size as i64,
        })
    }

    fn part1(self) -> Option<Self::Output> {
        let Day03 { pins, size } = self;
        let mut square_count = 0;

        for &(x, y) in pins.iter() {
            for side_length in 1..size {
                let top_right = (x + side_length, y);
                let bottom_left = (x, y + side_length);
                let bottom_right = (x + side_length, y + side_length);

                if pins.contains(&top_right)
                    && pins.contains(&bottom_left)
                    && pins.contains(&bottom_right)
                {
                    square_count += 1;
                }
            }
        }

        Some(square_count)
    }

    fn part2(self) -> Option<Self::Output> {
        let Day03 { pins, size } = self;
        let mut square_count = 0;

        for &(x, y) in pins.iter() {
            for side_length in 1..size {
                for spin in 0..=side_length {
                    let top_right = (x + side_length - spin, y + spin);
                    let bottom_left = (x - spin, y + side_length - spin);
                    let bottom_right = (x + side_length - 2 * spin, y + side_length);

                    if pins.contains(&top_right)
                        && pins.contains(&bottom_left)
                        && pins.contains(&bottom_right)
                    {
                        square_count += 1;
                    }
                }
            }
        }

        Some(square_count)
    }
}
