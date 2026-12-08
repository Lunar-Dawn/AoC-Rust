use std::collections::HashMap;

use good_lp::{
    Constraint, ProblemVariables, Solution, SolverModel, Variable, constraint, highs, variables,
};
use regex::regex;

use crate::runner;
use crate::util::DynResult;
use crate::util::point2i::Point2i;
use crate::util::vec2i::Vec2i;

runner!(2026, 07);

enum LocationHint<'a> {
    Absolute(&'a str, Point2i),
    Relative(&'a str, Vec2i, &'a str),
    Between(&'a str, &'a str, &'a str),
}

type ParsedData = (Point2i, Point2i);
fn parse_line(line: &str) -> DynResult<LocationHint<'_>> {
    if let Some((_, [location, x, y])) = regex!(r"(\w+) is at (-?\d+),(-?\d+)")
        .captures(line)
        .map(|c| c.extract())
    {
        return Ok(LocationHint::Absolute(
            location,
            Point2i::new(x.parse()?, y.parse()?),
        ));
    }
    if let Some((_, [location, x, y, reference])) =
        regex!(r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)")
            .captures(line)
            .map(|c| c.extract())
    {
        return Ok(LocationHint::Relative(
            location,
            Vec2i::new(x.parse()?, y.parse()?),
            reference,
        ));
    }
    if let Some((_, [location, reference_1, reference_2])) =
        regex!(r"(\w+) is between (\w+) and (\w+)")
            .captures(line)
            .map(|c| c.extract())
    {
        return Ok(LocationHint::Between(location, reference_1, reference_2));
    }

    unreachable!("Unrecognized direction")
}

struct LocationVariables<'a> {
    problem_variables: ProblemVariables,
    variable_map: HashMap<&'a str, (Variable, Variable)>,

    shovel_x: Variable,
    shovel_y: Variable,
    x_x: Variable,
    x_y: Variable,
}
impl<'a> LocationVariables<'a> {
    fn new() -> Self {
        variables! {problem_variables:
            shovel_x (integer);
            shovel_y (integer);
            x_x (integer);
            x_y (integer);
        }
        let variable_map = HashMap::from([("SHOVEL", (shovel_x, shovel_y)), ("X", (x_x, x_y))]);
        Self {
            problem_variables,
            variable_map,
            shovel_x,
            shovel_y,
            x_x,
            x_y,
        }
    }

    fn get_or_add_variables(&mut self, id: &'a str) -> (Variable, Variable) {
        if let Some(vars) = self.variable_map.get(id) {
            return *vars;
        }

        let pair = (
            self.problem_variables.add_variable(),
            self.problem_variables.add_variable(),
        );
        self.variable_map.insert(id, pair);
        pair
    }

    fn create_constraint(&mut self, hint: &LocationHint<'a>) -> [Constraint; 2] {
        match hint {
            LocationHint::Absolute(location_name, p) => {
                let (p_x, p_y) = self.get_or_add_variables(location_name);
                [
                    constraint!(p_x == p.x as f64),
                    constraint!(p_y == p.y as f64),
                ]
            }
            LocationHint::Relative(location_name, offset, anchor) => {
                let (p_x, p_y) = self.get_or_add_variables(location_name);
                let (a_x, a_y) = self.get_or_add_variables(anchor);

                [
                    constraint!(p_x == a_x + offset.x as f64),
                    constraint!(p_y == a_y + offset.y as f64),
                ]
            }
            LocationHint::Between(location_name, anchor_1, anchor_2) => {
                let (p_x, p_y) = self.get_or_add_variables(location_name);
                let (a1_x, a1_y) = self.get_or_add_variables(anchor_1);
                let (a2_x, a2_y) = self.get_or_add_variables(anchor_2);

                [
                    constraint!(p_x == (a1_x + a2_x) / 2),
                    constraint!(p_y == (a1_y + a2_y) / 2),
                ]
            }
        }
    }

    fn calculate_constraints(&mut self, instructions: &Vec<LocationHint<'a>>) -> Vec<Constraint> {
        instructions
            .iter()
            .flat_map(|h| self.create_constraint(h))
            .collect() // I don't like this collect, but getting rid of it would need a lot of ugly refactoring
    }
}

fn parse(input: &str) -> DynResult<ParsedData> {
    let instructions = input.lines().map(parse_line).collect::<DynResult<_>>()?;
    let mut variables = LocationVariables::new();

    let constraints = variables.calculate_constraints(&instructions);

    let solution = variables
        .problem_variables
        .maximise(0)
        .using(highs)
        .with_all(constraints)
        .solve()?;

    Ok((
        Point2i::new(
            solution.value(variables.shovel_x) as i64,
            solution.value(variables.shovel_y) as i64,
        ),
        Point2i::new(
            solution.value(variables.x_x) as i64,
            solution.value(variables.x_y) as i64,
        ),
    ))
}

fn part1((shovel_pos, _): &ParsedData) -> Point2i {
    *shovel_pos
}

fn part2((_, x_pos): &ParsedData) -> Point2i {
    *x_pos
}
