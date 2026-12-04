use std::error::Error;
use std::fmt::Formatter;

use crate::runner;
use crate::util::DynResult;
use crate::util::lists::instance_counts;

runner!(2026, 02);

type Waypoints = Vec<i8>;

#[derive(Debug, Clone)]
struct InvalidColour {
    c: char,
    pos: usize,
}
impl std::fmt::Display for InvalidColour {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Invalid colour char '{}' at position {}",
            self.c, self.pos
        )
    }
}
impl Error for InvalidColour {}

fn char_to_waypoint(c: char, pos: usize) -> Result<i8, InvalidColour> {
    match c {
        'r' => Ok(0),
        'o' => Ok(1),
        'y' => Ok(2),
        'g' => Ok(3),
        'b' => Ok(4),
        'v' => Ok(5),
        _ => Err(InvalidColour { c, pos }),
    }
}

fn parse(input: &str) -> DynResult<Waypoints> {
    Ok(input
        .trim()
        .chars()
        .enumerate()
        .map(|(pos, c)| char_to_waypoint(c, pos))
        .collect::<Result<_, _>>()?)
}

fn waypoint_distance(from: i8, to: i8) -> u8 {
    ((to - from - 1).rem_euclid(6) + 1) as u8
}

fn part1(waypoints: &Waypoints) -> u64 {
    let mut pos = 0;
    let mut total_distance = 0;

    for &p in waypoints {
        let distance = waypoint_distance(pos, p);
        total_distance += distance as u64;
        pos = p;
    }

    total_distance
}
fn part2(waypoints: &Waypoints) -> u64 {
    let waypoint_counts = instance_counts(waypoints.iter());
    let mut waypoint_counts = Vec::from_iter(waypoint_counts);

    let mut pos = 0;
    let mut total_distance = 0;

    while !waypoint_counts.is_empty() {
        waypoint_counts.sort_by_key(|(waypoint, _)| waypoint_distance(pos, *waypoint));

        let Some((next_waypoint, count)) = waypoint_counts.pop() else {
            unreachable!("waypoint_counts has already been checked to be non-empty");
        };

        total_distance += waypoint_distance(pos, next_waypoint) as u64 + 6 * (count as u64 - 1);
        pos = next_waypoint;
    }

    total_distance
}
