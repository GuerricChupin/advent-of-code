use std::collections::{HashMap, HashSet, VecDeque};

use regex::Regex;

use crate::puzzle::Puzzle;

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
struct Id(u64);

impl Id {
    fn value(self) -> u64 {
        self.0
    }
}

pub struct Day06 {
    connections: HashMap<Id, HashSet<Id>>,
}

// Idea: the ID at the center of the grid is the one that connects to all other IDs the quickest
fn connection_graph(id: Id, connections: &HashMap<Id, HashSet<Id>>) -> HashMap<Id, i64> {
    let mut graph = HashMap::new();
    let mut to_explore = VecDeque::from([(id, 0)]);

    while let Some((node, dist)) = to_explore.pop_front() {
        match graph.get(&node).filter(|&&known_dist| known_dist <= dist) {
            None => {
                let _ = graph.insert(node, dist);
                for &connected in connections.get(&node).unwrap_or(&HashSet::new()).iter() {
                    to_explore.push_back((connected, dist + 1));
                }
            }
            Some(_) => (),
        }
    }

    graph
}

impl Puzzle for Day06 {
    type Output = String;

    fn parse(input: &str) -> Option<Self> {
        let re_main = Regex::new(r"(?<from>\d+)-(?<to>\d+)").unwrap();
        let re_other = Regex::new(r",(?<other>\d+)").unwrap();
        let mut connections = HashMap::new();
        for line in input.lines() {
            if let Some(main_captures) = re_main.captures(line) {
                let from = Id(main_captures["from"].parse::<u64>().ok()?);
                for to in std::iter::once(main_captures["to"].parse::<u64>().ok()).chain(
                    re_other
                        .captures_iter(line)
                        .map(|caps| caps["other"].parse::<u64>().ok()),
                ) {
                    let to = Id(to?);
                    let _ = connections.entry(from).or_insert(HashSet::new()).insert(to);
                    let _ = connections.entry(to).or_insert(HashSet::new()).insert(from);
                }
            }
        }

        Some(Day06 { connections })
    }

    fn part1(self) -> Option<Self::Output> {
        let mut best_node = None;
        let mut opt_smallest_distance = None;

        for (&node, _) in self.connections.iter() {
            let graph = connection_graph(node, &self.connections);
            let distance = graph.values().max().cloned().unwrap_or(0);

            if opt_smallest_distance
                .map(|smallest_distance| distance < smallest_distance)
                .unwrap_or(true)
            {
                best_node = Some(node);
                opt_smallest_distance = Some(distance);
            }
        }

        best_node.map(|node| format!("{}", node.value()))
    }

    fn part2(self) -> Option<Self::Output> {
        let node = Id(2026);
        let graph = connection_graph(node, &self.connections);
        let nodes = [
            (Id(1), (47, 30), *graph.get(&Id(1))?),
            (Id(2), (29, 59), *graph.get(&Id(2))?),
            (Id(3), (56, 35), *graph.get(&Id(3))?),
        ];
        let u_lines = nodes.map(|(_, (cx, cy), r)| {
            let u = cx + cy;
            [u - r, u + r]
        });
        let v_lines = nodes.map(|(_, (cx, cy), r)| {
            let v = cx - cy;
            [v - r, v + r]
        });

        let mut hits = HashSet::new();
        for &u in u_lines.iter().flatten() {
            for &v in v_lines.iter().flatten() {
                if nodes.iter().all(|&(_, (cx, cy), r)| {
                    let cu = cx + cy;
                    let cv = cx - cy;
                    let m_r = (u - cu).abs().max((v - cv).abs());
                    m_r == r
                }) {
                    let x = (u + v) / 2;
                    let y = (u - v) / 2;
                    hits.insert((x, y));
                }
            }
        }
        for &(x, y) in hits.iter() {
            for (_, (cx, cy), r) in nodes {
                println!("(x, y)   = ({}, {})", x, y);
                println!("(cx, cy) = ({}, {})", cx, cy);
                println!("r        = {}", r);
                println!("dist     = {}", (cx - x).abs() + (cy - y).abs());
            }
        }

        println!("{:?}", hits);

        None
    }
}
