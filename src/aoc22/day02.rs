use crate::puzzle::Puzzle;

#[derive(Clone, Copy)]
enum Move {
    Rock,
    Paper,
    Scissor,
}

impl Move {
    fn score(self) -> u64 {
        match self {
            Move::Rock => 1,
            Move::Paper => 2,
            Move::Scissor => 3,
        }
    }
}

#[derive(Clone, Copy)]
enum Outcome {
    Win,
    Draw,
    Lose,
}

impl Outcome {
    fn score(self) -> u64 {
        match self {
            Outcome::Win => 6,
            Outcome::Draw => 3,
            Outcome::Lose => 0,
        }
    }
}

#[derive(Clone, Copy)]
struct Game {
    opponent: Move,
    own: Move,
    desired_outcome: Outcome,
}

impl Game {
    fn outcome(self) -> Outcome {
        match (self.own, self.opponent) {
            (Move::Rock, Move::Rock)
            | (Move::Paper, Move::Paper)
            | (Move::Scissor, Move::Scissor) => Outcome::Draw,
            (Move::Rock, Move::Paper) => Outcome::Lose,
            (Move::Rock, Move::Scissor) => Outcome::Win,
            (Move::Paper, Move::Rock) => Outcome::Win,
            (Move::Paper, Move::Scissor) => Outcome::Lose,
            (Move::Scissor, Move::Rock) => Outcome::Lose,
            (Move::Scissor, Move::Paper) => Outcome::Win,
        }
    }

    fn fix(&mut self) {
        self.own = match (self.opponent, self.desired_outcome) {
            (m, Outcome::Draw) => m,
            (Move::Rock, Outcome::Win) => Move::Paper,
            (Move::Rock, Outcome::Lose) => Move::Scissor,
            (Move::Paper, Outcome::Win) => Move::Scissor,
            (Move::Paper, Outcome::Lose) => Move::Rock,
            (Move::Scissor, Outcome::Win) => Move::Rock,
            (Move::Scissor, Outcome::Lose) => Move::Paper,
        }
    }

    fn score(self) -> u64 {
        let outcome_score = self.outcome().score();
        let move_score = self.own.score();

        outcome_score + move_score
    }
}

pub struct Day02 {
    games: Vec<Game>,
}

impl Puzzle for Day02 {
    type Output = u64;

    fn parse(input: &str) -> Option<Self> {
        Some(Day02 {
            games: input
                .lines()
                .map(|line| {
                    let mut words = line.split_whitespace();
                    let opponent = words.next()?;
                    let own = words.next()?;

                    let opponent = match opponent {
                        "A" => Move::Rock,
                        "B" => Move::Paper,
                        "C" => Move::Scissor,
                        _ => return None,
                    };
                    let (own, desired_outcome) = match own {
                        "X" => (Move::Rock, Outcome::Lose),
                        "Y" => (Move::Paper, Outcome::Draw),
                        "Z" => (Move::Scissor, Outcome::Win),
                        _ => return None,
                    };

                    Some(Game {
                        opponent,
                        own,
                        desired_outcome,
                    })
                })
                .collect::<Option<Vec<_>>>()?,
        })
    }

    fn part1(self) -> Option<Self::Output> {
        Some(self.games.into_iter().map(|game| game.score()).sum())
    }

    fn part2(self) -> Option<Self::Output> {
        Some(
            self.games
                .into_iter()
                .map(|mut game| {
                    game.fix();
                    game
                })
                .map(|game| game.score())
                .sum(),
        )
    }
}
