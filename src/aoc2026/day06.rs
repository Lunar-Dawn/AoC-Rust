use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{Debug, Display, Formatter};

use crate::runner;
use crate::util::grid::{Grid, VectorGrid};
use crate::util::parse::{scan_integers, take_integers};
use crate::util::pathfinding::dijkstra_all_costs_from;
use crate::util::point2i::Point2i;

runner!(2026, 06);

#[derive(Debug)]
struct Light {
    id: usize,
    neighbours: BTreeSet<usize>,
    pos: Point2i,
}
impl Light {
    fn new_empty(id: usize) -> Self {
        Self {
            id,
            neighbours: BTreeSet::new(),
            pos: Point2i::new(0, 0),
        }
    }
}

type ParsedData = VectorGrid<usize>;

#[derive(Debug)]
enum LightParseError {
    MissingId,
    MissingNeighbours,
}
impl Display for LightParseError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            LightParseError::MissingId => write!(f, "Missing light id"),
            LightParseError::MissingNeighbours => write!(f, "Missing neighbour list"),
        }
    }
}
impl Error for LightParseError {}

fn parse_line(str: &str) -> Result<(usize, Vec<usize>), LightParseError> {
    let (str, [light_id]) = take_integers(str).map_err(|_| LightParseError::MissingId)?;
    let neighbour_ids = scan_integers(str);
    if neighbour_ids.is_empty() {
        return Err(LightParseError::MissingNeighbours);
    }

    Ok((light_id, neighbour_ids))
}
/// Build an adjacency list of the lights, including the implicit ones only mentioned as neighbours.
fn build_adjacency_map(input: &str) -> Result<BTreeMap<usize, Light>, LightParseError> {
    let mut lights = BTreeMap::new();

    input.lines().map(parse_line).try_for_each(|p| {
        let (light_id, neighbours) = p?;

        let light = lights
            .entry(light_id)
            .or_insert_with(|| Light::new_empty(light_id));
        light.neighbours.extend(neighbours.iter());

        for neighbour_id in neighbours {
            lights
                .entry(neighbour_id)
                .or_insert_with(|| Light::new_empty(neighbour_id))
                .neighbours
                .insert(light_id);
        }

        Ok(())
    })?;
    Ok(lights)
}

fn find_corners(lights: &BTreeMap<usize, Light>) -> [&Light; 4] {
    lights
        .iter()
        .filter_map(|(_, l)| (l.neighbours.len() == 2).then_some(l))
        .collect::<Vec<_>>()
        .try_into()
        .unwrap()
}

fn parse(input: &str) -> Result<ParsedData, LightParseError> {
    let mut lights = build_adjacency_map(input)?;

    let neighbour_finder = |light_id: &usize| {
        lights
            .get(light_id)
            .unwrap()
            .neighbours
            .iter()
            .map(|id| (1u64, *id))
            .collect()
    };

    let mut corners = find_corners(&lights);
    // Pick a corner, any corner
    let first_corner = corners[0];
    // Find all distances to it
    let first_corner_distances = dijkstra_all_costs_from(first_corner.id, neighbour_finder);

    // Sort by distance from first corner
    corners.sort_by_key(|light| first_corner_distances.cost_to(light.id));

    // Pick an adjacent corner
    let second_corner = corners[1];
    // Find all distances to it as well
    let second_corner_distances = dijkstra_all_costs_from(second_corner.id, neighbour_finder);

    let side_len = (lights.len() as f64).sqrt() as u64;
    let mut grid = VectorGrid::new(side_len as usize, side_len as usize, 0);

    for (&id, light) in lights.iter_mut() {
        let first_dist = *first_corner_distances.cost_to(id).unwrap();
        let second_dist = *second_corner_distances.cost_to(id).unwrap();

        let y = (first_dist + second_dist + 1 - side_len) / 2;
        let x = first_dist - y;

        let pos = Point2i::new(x as i64, y as i64);

        *grid.get_mut(&pos).unwrap() = id;

        light.pos = pos;
    }

    println!("{:5}", grid);

    Ok(grid)
}

fn part1(grid: &ParsedData) -> usize {
    let centre = grid.bottom_right_corner() / 2;

    *grid.get(&centre).unwrap()
}

const DEST_1: Point2i = Point2i::new(47, 30);
const DEST_2: Point2i = Point2i::new(29, 59);
const DEST_3: Point2i = Point2i::new(56, 35);

fn test_transform(
    rotations: i64,
    flip: bool,
    grid: &ParsedData,
    raw_pos_1: &Point2i,
    raw_pos_2: &Point2i,
    raw_pos_3: &Point2i,
    raw_pos_2026: &Point2i,
) -> Option<Point2i> {
    let transform = |mut p: Point2i| {
        for _ in 0..rotations {
            let x = grid.width() as i64 - p.y - 1;
            p.y = p.x;
            p.x = x;
        }

        if flip {
            p.x = grid.width() as i64 - p.x - 1;
        }

        p
    };

    let offset = transform(*raw_pos_1).vec_to(&DEST_1);

    println!(
        "{} {} {}",
        transform(*raw_pos_1) + offset,
        transform(*raw_pos_2) + offset,
        transform(*raw_pos_3) + offset
    );

    if transform(*raw_pos_2) + offset != DEST_2 {
        return None;
    }
    if transform(*raw_pos_3) + offset != DEST_3 {
        return None;
    }

    Some(transform(*raw_pos_2026) + offset)
}
fn part2(grid: &ParsedData) -> Point2i {
    let mut raw_pos_1 = Point2i::new(0, 0);
    let mut raw_pos_2 = Point2i::new(0, 0);
    let mut raw_pos_3 = Point2i::new(0, 0);
    let mut raw_pos_2026 = Point2i::new(0, 0);

    for (pos, id) in grid.enumerated_iter() {
        if *id == 1 {
            raw_pos_1 = pos
        }
        if *id == 2 {
            raw_pos_2 = pos
        }
        if *id == 3 {
            raw_pos_3 = pos
        }
        if *id == 2026 {
            raw_pos_2026 = pos
        }
    }

    for r in 0..4 {
        if let Some(pos) = test_transform(
            r,
            false,
            &grid,
            &raw_pos_1,
            &raw_pos_2,
            &raw_pos_3,
            &raw_pos_2026,
        ) {
            return pos;
        }
        if let Some(pos) = test_transform(
            r,
            true,
            &grid,
            &raw_pos_1,
            &raw_pos_2,
            &raw_pos_3,
            &raw_pos_2026,
        ) {
            return pos;
        }
    }

    unreachable!("No answer found")
}
