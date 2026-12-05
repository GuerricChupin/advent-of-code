use std::collections::{HashMap, HashSet};

use regex::Regex;

use crate::puzzle::Puzzle;

#[derive(Debug, Clone, Copy)]
enum Instruction {
    Press(u64),
    Mul(u64),
    Div(u64),
    Change(u64, u64),
    Octal,
    Backspace,
}

struct Screen {
    value: u64,
}

impl Screen {
    fn new() -> Self {
        Self { value: 0 }
    }

    fn instr(&mut self, instruction: Instruction) {
        match instruction {
            Instruction::Press(n) => {
                self.value *= 10;
                self.value += n;
            }
            Instruction::Mul(m) => {
                self.value *= m;
            }
            Instruction::Div(m) => {
                self.value /= m;
            }
            Instruction::Change(from, to) => {
                let mut old_value = self.value;
                let mut new_value = 0;
                let mut digit = 0;

                loop {
                    let unit = old_value % 10;
                    new_value =
                        new_value + 10_u64.pow(digit) * if unit == from { to } else { unit };
                    old_value = old_value / 10;
                    digit += 1;

                    if old_value == 0 {
                        break;
                    }
                }

                self.value = new_value;
            }
            Instruction::Octal => {
                let mut old_value = self.value;
                let mut new_value = 0;
                let mut digit = 0;

                while old_value > 0 {
                    new_value = new_value + 10_u64.pow(digit) * (old_value % 8);
                    old_value = old_value / 8;
                    digit += 1;
                }

                self.value = new_value;
            }
            Instruction::Backspace => {
                self.value /= 10;
            }
        }
    }

    fn value(&self) -> u64 {
        self.value
    }
}
//
// choices :: [a] -> [[a]]
// choices [] = [[]]
// choices (x : xs) = fmap (x :) (choices xs) ++ choices xs

fn pick(
    choices: Vec<Vec<Instruction>>,
    options: &[Instruction],
    size: usize,
) -> Vec<Vec<Instruction>> {
    if size > 0 {
        let mut new_choices = Vec::new();
        for instruction in options {
            let new_choice = vec![*instruction];
            new_choices.push(new_choice);
        }
        for choice in choices.into_iter() {
            for instruction in options {
                let mut new_choice = choice.clone();
                new_choice.push(*instruction);
                new_choices.push(new_choice);
            }
        }
        pick(new_choices, options, size - 1)
    } else {
        choices
    }
}

pub struct Day05 {
    instructions: Vec<Instruction>,
}

impl Puzzle for Day05 {
    type Output = u64;

    fn parse(input: &str) -> Option<Self> {
        let mut instructions = Vec::new();

        let press = Regex::new(r"\[(?<value>\d+)\]").unwrap();
        let mul = Regex::new(r"\[\*(?<value>\d+)\]").unwrap();
        let div = Regex::new(r"\[/(?<value>\d+)\]").unwrap();
        let change = Regex::new(r"\[(?<from>\d+)->(?<to>\d+)\]").unwrap();
        let oct = Regex::new(r"\[oct\]").unwrap();
        let bksp = Regex::new(r"\[bksp\]").unwrap();

        for instr in input.split(' ') {
            if let Some(caps) = press.captures(instr) {
                instructions.push(Instruction::Press(caps["value"].parse::<u64>().unwrap()))
            }
            if let Some(caps) = mul.captures(instr) {
                instructions.push(Instruction::Mul(caps["value"].parse::<u64>().unwrap()))
            }
            if let Some(caps) = div.captures(instr) {
                instructions.push(Instruction::Div(caps["value"].parse::<u64>().unwrap()))
            }
            if let Some(caps) = change.captures(instr) {
                instructions.push(Instruction::Change(
                    caps["from"].parse::<u64>().unwrap(),
                    caps["to"].parse::<u64>().unwrap(),
                ))
            }
            if let Some(_) = oct.captures(instr) {
                instructions.push(Instruction::Octal);
            }
            if let Some(_) = bksp.captures(instr) {
                instructions.push(Instruction::Backspace);
            }
        }

        Some(Day05 { instructions })
    }

    fn part1(self) -> Option<Self::Output> {
        let possibilities = pick(Vec::new(), &self.instructions, 3);
        let mut numbers = HashMap::new();
        for possibility in possibilities {
            let mut screen = Screen::new();
            for &instr in possibility.iter() {
                screen.instr(instr);
            }
            let value = screen.value();
            let _ = numbers.insert(value, possibility);
        }
        Some(numbers.into_iter().map(|(k, _)| k).sum())
    }

    fn part2(self) -> Option<Self::Output> {
        None
    }
}
