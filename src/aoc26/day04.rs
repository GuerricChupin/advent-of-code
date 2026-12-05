use crate::puzzle::Puzzle;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

pub struct Day04 {
    barcodes: Vec<Vec<Option<Color>>>,
}

fn compatible_chunks(c1: &[Option<Color>], c2: &[Option<Color>]) -> bool {
    c1.iter().zip(c2.iter()).all(|(&p, &q)| match (p, q) {
        (None, None) => true,
        (Some(_), None) => true,
        (None, Some(_)) => true,
        (Some(p), Some(q)) => p == q,
    })
}

fn smallest_matching_chunk_size(tape: &[Option<Color>]) -> Option<i64> {
    'iterate_chunk_size: for chunk_size in 1..=tape.len() {
        let mut to_drop = 0;
        loop {
            let mut chunks = tape.chunks(chunk_size).skip(to_drop);

            match chunks.next() {
                None => return Some(chunk_size as i64),
                Some(first_chunk) => {
                    if chunks.all(|chunk| compatible_chunks(first_chunk, chunk)) {
                        to_drop += 1
                    } else {
                        continue 'iterate_chunk_size;
                    }
                }
            }
        }
    }

    None
}

impl Puzzle for Day04 {
    type Output = i64;

    fn parse(input: &str) -> Option<Self> {
        let mut barcodes = Vec::new();

        for line in input.lines() {
            let mut barcode = Vec::new();

            for c in line.chars() {
                let opt_c = match c {
                    'r' => Some(Some(Color::Red)),
                    'o' => Some(Some(Color::Orange)),
                    'y' => Some(Some(Color::Yellow)),
                    'g' => Some(Some(Color::Green)),
                    'b' => Some(Some(Color::Blue)),
                    'v' => Some(Some(Color::Violet)),
                    '?' => Some(None),
                    _ => None,
                };

                if let Some(color) = opt_c {
                    barcode.push(color);
                }
            }

            barcodes.push(barcode);
        }

        Some(Day04 { barcodes })
    }

    fn part1(self) -> Option<Self::Output> {
        let mut instructions = 0;

        for barcode in self.barcodes.into_iter() {
            let smallest_chunk = smallest_matching_chunk_size(&barcode)?;
            instructions += smallest_chunk;
        }

        Some(instructions)
    }

    fn part2(self) -> Option<Self::Output> {
        let mut long_barcode = Vec::new();
        for mut barcode in self.barcodes.into_iter() {
            long_barcode.append(&mut barcode);
        }

        let instructions = smallest_matching_chunk_size(&long_barcode)?;

        Some(instructions)
    }
}
