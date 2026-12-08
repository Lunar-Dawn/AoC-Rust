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

#[derive(Debug, Clone)]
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

fn get_or_add_variables<'a, 'b>(
    id: &'a str,
    problem_variables: &'b mut ProblemVariables,
    variables: &'b mut HashMap<&'a str, (Variable, Variable)>,
) -> (Variable, Variable) {
    if let Some(vars) = variables.get(id) {
        return *vars;
    }

    let pair = (
        problem_variables.add_variable(),
        problem_variables.add_variable(),
    );
    variables.insert(id, pair);
    pair
}

fn add_constraints<'a, 'b>(
    instructions: &'a Vec<LocationHint<'a>>,
    problem_variables: &'b mut ProblemVariables,
    variables: &'b mut HashMap<&'a str, (Variable, Variable)>,
    constraints: &'b mut Vec<Constraint>,
) {
    for instruction in instructions {
        match instruction {
            LocationHint::Absolute(location, p) => {
                let (p_x, p_y) = get_or_add_variables(location, problem_variables, variables);
                constraints.push(constraint!(p_x == p.x as f64));
                constraints.push(constraint!(p_y == p.y as f64));
            }
            LocationHint::Relative(location, offset, anchor) => {
                let (p_x, p_y) = get_or_add_variables(location, problem_variables, variables);
                let (a_x, a_y) = get_or_add_variables(anchor, problem_variables, variables);

                constraints.push(constraint!(p_x == a_x + offset.x as f64));
                constraints.push(constraint!(p_y == a_y + offset.y as f64));
            }
            LocationHint::Between(location, anchor_1, anchor_2) => {
                let (p_x, p_y) = get_or_add_variables(location, problem_variables, variables);
                let (a1_x, a1_y) = get_or_add_variables(anchor_1, problem_variables, variables);
                let (a2_x, a2_y) = get_or_add_variables(anchor_2, problem_variables, variables);

                constraints.push(constraint!(p_x == (a1_x + a2_x) / 2));
                constraints.push(constraint!(p_y == (a1_y + a2_y) / 2));
            }
        }
    }
}
fn parse(input: &str) -> DynResult<ParsedData> {
    let instructions = input.lines().map(parse_line).collect::<DynResult<_>>()?;

    variables! {problem_variables:
        shovel_x (integer);
        shovel_y (integer);
        x_x (integer);
        x_y (integer);
    }
    let mut variables = HashMap::from([("SHOVEL", (shovel_x, shovel_y)), ("X", (x_x, x_y))]);
    let mut constraints = Vec::new();

    add_constraints(
        &instructions,
        &mut problem_variables,
        &mut variables,
        &mut constraints,
    );

    let solution = problem_variables
        .maximise(0)
        .using(highs)
        .with_all(constraints)
        .solve()?;

    Ok((
        Point2i::new(
            solution.value(shovel_x) as i64,
            solution.value(shovel_y) as i64,
        ),
        Point2i::new(solution.value(x_x) as i64, solution.value(x_y) as i64),
    ))
}

fn part1(instructions: &ParsedData) -> Point2i {
    instructions.0
}

fn part2(instructions: &ParsedData) -> Point2i {
    instructions.1
}
