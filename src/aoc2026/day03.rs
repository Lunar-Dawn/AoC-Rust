use crate::runner;
use crate::util::DynResult;
use crate::util::grid::{Grid, VectorGrid};

runner!(2026, 03);

type ParsedData = (u64, u64);
fn parse(input: &str) -> DynResult<ParsedData> {
    // Make a grid with the characters
    let map = VectorGrid::from_2d_vec(input.lines().map(|l| l.chars().collect()).collect());

    // Isolate the trees so they can be iterated sparsely
    let tree_vec: Vec<_> = map
        .enumerated_iter()
        .filter(|(_, c)| **c == '#')
        .map(|(pos, _)| pos)
        .collect();

    let mut axis_aligned_squares = 0;
    let mut total_squares = 0;

    for (start_i, start_point) in tree_vec.iter().enumerate() {
        for second_point in &tree_vec[start_i..tree_vec.len()] {
            // Make sure the second point is to the right of the start
            // (Due to the insertion order it is guaranteed to be at the same or higher y)
            if second_point.x <= start_point.x {
                continue;
            }

            // How far we need to move from the first point to the second
            let difference = start_point.vec_to(second_point);

            let third_point = start_point + difference.turn_clockwise();
            let fourth_point = second_point + difference.turn_clockwise();

            if map.get(&third_point) == Some(&'#') && map.get(&fourth_point) == Some(&'#') {
                total_squares += 1;

                if difference.x == 0 || difference.y == 0 {
                    axis_aligned_squares += 1;
                }
            }
        }
    }

    Ok((axis_aligned_squares, total_squares))
}

fn part1((axis_aligned_squares, _): &ParsedData) -> u64 {
    *axis_aligned_squares
}
fn part2((_, total_squares): &ParsedData) -> u64 {
    *total_squares
}
