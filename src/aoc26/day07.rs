use std::collections::HashMap;

use regex::Regex;

use crate::puzzle::Puzzle;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Id(String);

#[derive(Debug)]
enum Constraint {
    Between {
        target: Id,
        from: Id,
        to: Id,
    },
    At {
        target: Id,
        position: (i64, i64),
    },
    From {
        target: Id,
        origin: Id,
        delta: (i64, i64),
    },
}

impl Constraint {
    fn assert(&self, solver: &z3::Solver, context: &mut HashMap<Id, Z3Pos>) {
        match self {
            Constraint::Between { target, from, to } => {
                let (target_x, target_y) = get_from_context(context, target);
                let (from_x, from_y) = get_from_context(context, from);
                let (to_x, to_y) = get_from_context(context, to);
                solver.assert((target_x * z3::ast::Real::from_rational(2, 1)).eq((from_x + to_x)));
                solver.assert((target_y * z3::ast::Real::from_rational(2, 1)).eq((from_y + to_y)));
            }
            Constraint::At {
                target,
                position: (x, y),
            } => {
                let (solver_x, solver_y) = get_from_context(context, target);
                solver.assert(solver_x.eq(z3::ast::Real::from_rational(*x, 1)));
                solver.assert(solver_y.eq(z3::ast::Real::from_rational(*y, 1)));
            }
            Constraint::From {
                target,
                origin,
                delta: (dx, dy),
            } => {
                let (target_x, target_y) = get_from_context(context, target);
                let (origin_x, origin_y) = get_from_context(context, origin);
                solver.assert(target_x.eq(origin_x + z3::ast::Real::from_rational(*dx, 1)));
                solver.assert(target_y.eq(origin_y + z3::ast::Real::from_rational(*dy, 1)));
            }
        }
    }
}

type Z3Pos = (z3::ast::Real, z3::ast::Real);

fn get_from_context(context: &mut HashMap<Id, Z3Pos>, id: &Id) -> Z3Pos {
    match context.get(id) {
        None => {
            let z3_var_x = z3::ast::Real::fresh_const(&format!("{}_x", id.0));
            let z3_var_y = z3::ast::Real::fresh_const(&format!("{}_y", id.0));
            let z3_var = (z3_var_x, z3_var_y);
            let _ = context.insert(id.clone(), z3_var.clone());
            z3_var
        }
        Some(pos) => pos.clone(),
    }
}

pub struct Day07 {
    constraints: Vec<Constraint>,
}

impl Puzzle for Day07 {
    type Output = String;

    fn parse(input: &str) -> Option<Self> {
        let at_re = Regex::new(r"(?<target>.+) is at (?<x>\d+),(?<y>\d+)").unwrap();
        let from_re =
            Regex::new(r"(?<target>.+) is (?<x>[+-]?\d+),(?<y>[+-]?\d+) from (?<origin>.+)")
                .unwrap();
        let between_re = Regex::new(r"(?<target>.+) is between (?<from>.+) and (?<to>.+)").unwrap();

        let mut constraints = Vec::new();

        for line in input.lines() {
            if let Some(at) = at_re.captures(line) {
                constraints.push(Constraint::At {
                    target: Id(String::from(&at["target"])),
                    position: (at["x"].parse().unwrap(), at["y"].parse().unwrap()),
                })
            } else if let Some(from) = from_re.captures(line) {
                constraints.push(Constraint::From {
                    target: Id(String::from(&from["target"])),
                    origin: Id(String::from(&from["origin"])),
                    delta: (from["x"].parse().unwrap(), from["y"].parse().unwrap()),
                })
            } else if let Some(between) = between_re.captures(line) {
                constraints.push(Constraint::Between {
                    target: Id(String::from(&between["target"])),
                    from: Id(String::from(&between["from"])),
                    to: Id(String::from(&between["to"])),
                })
            } else {
                return None;
            }
        }

        Some(Day07 { constraints })
    }

    fn part1(self) -> Option<Self::Output> {
        let solver = z3::Solver::new();
        let mut context = HashMap::new();

        for constraint in self.constraints {
            constraint.assert(&solver, &mut context);
        }

        let shovel = Id(String::from("SHOVEL"));
        let (shovel_x, shovel_y) = get_from_context(&mut context, &shovel);

        let (x, y) = solver.check_and_get_model((shovel_x, shovel_y), true)?;

        Some(format!("{},{}", x, y))
    }

    fn part2(self) -> Option<Self::Output> {
        let solver = z3::Solver::new();
        let mut context = HashMap::new();

        for constraint in self.constraints.iter() {
            solver.push();
            constraint.assert(&solver, &mut context);
        }

        let (treasure_x, treasure_y) = get_from_context(&mut context, &Id(String::from("X")));
        let (x, y) = solver.check_and_get_model((treasure_x, treasure_y), true)?;

        Some(format!("{},{}", x, y))
    }
}
