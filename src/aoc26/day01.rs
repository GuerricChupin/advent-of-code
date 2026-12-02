use std::collections::HashMap;

use crate::puzzle::Puzzle;

pub struct Day01 {
    ids: HashMap<i64, u32>,
}

impl Puzzle for Day01 {
    type Output = i64;

    fn parse(input: &str) -> Option<Self> {
        let mut ids = HashMap::new();

        for id in input.lines() {
            let id = id.parse::<i64>().ok()?;
            let _ = ids.entry(id).and_modify(|freq| *freq += 1).or_insert(1);
        }

        Some(Day01 { ids })
    }

    fn part1(self) -> Option<Self::Output> {
        let mut ids = self.ids.into_iter().collect::<Vec<_>>();
        ids.sort_by(|(_, f1), (_, f2)| f1.cmp(f2));
        Some(
            ids.into_iter()
                .rev()
                .take(3)
                .fold(1, |acc, (id, _)| acc * id),
        )
    }

    fn part2(self) -> Option<Self::Output> {
        let mut ids = self.ids.into_iter().collect::<Vec<_>>();
        ids.sort_by(|(_, f1), (_, f2)| f1.cmp(f2));
        Some(ids.into_iter().take(3).fold(1, |acc, (id, _)| acc * id))
    }
}
