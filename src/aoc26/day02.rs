use std::collections::HashMap;

use crate::puzzle::Puzzle;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn distance(self, other: Color) -> i64 {
        match (((other as u8 + 6) - self as u8) % 6) as i64 {
            0 => 6,
            distance => distance,
        }
    }
}

fn go_to_furthest(colors: &mut HashMap<Color, u32>, current: Color) -> Option<(Color, i64)> {
    let furthest = colors
        .iter()
        .filter(|(_, &freq)| freq > 0)
        .map(|(&c, _)| (c, current.distance(c)))
        .max_by(|(_, d1), (_, d2)| d1.cmp(d2))
        .map(|(c, _)| c)?;
    let _ = colors.entry(furthest).and_modify(|f| *f -= 1);
    Some((furthest, current.distance(furthest)))
}

pub struct Day02 {
    waypoints: Vec<Color>,
}

impl Puzzle for Day02 {
    type Output = i64;

    fn parse(input: &str) -> Option<Self> {
        let mut waypoints = Vec::new();
        for c in input.chars() {
            let opt_wp = match c {
                'r' => Some(Color::Red),
                'o' => Some(Color::Orange),
                'y' => Some(Color::Yellow),
                'g' => Some(Color::Green),
                'b' => Some(Color::Blue),
                'v' => Some(Color::Violet),
                _ => None,
            };

            if let Some(wp) = opt_wp {
                waypoints.push(wp);
            }
        }

        Some(Day02 { waypoints })
    }

    fn part1(self) -> Option<Self::Output> {
        let mut start = Color::Red;
        let mut distance = 0;
        for wp in self.waypoints.into_iter() {
            distance += start.distance(wp);
            start = wp;
        }
        Some(distance)
    }

    fn part2(self) -> Option<Self::Output> {
        let mut available_colors = HashMap::new();
        for color in self.waypoints.into_iter() {
            let _ = available_colors
                .entry(color)
                .and_modify(|freq| *freq += 1)
                .or_insert(1);
        }

        let mut current = Color::Red;
        let mut distance = 0;

        loop {
            match available_colors.get(&current) {
                Some(0) | None => match go_to_furthest(&mut available_colors, current) {
                    Some((furthest, cost)) => {
                        current = furthest;
                        distance += cost;
                    }
                    None => break,
                },
                Some(&ct) => {
                    distance += (ct as i64) * 6;
                    available_colors.remove(&current);
                }
            }
        }

        Some(distance)
    }
}
