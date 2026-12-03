use std::collections::BTreeSet;

use crate::runner;
use crate::util::DynResult;
use crate::util::point2i::Point2i;

runner!();

type ParsedData = (u64, u64);
fn parse(input: &str) -> DynResult<ParsedData> {
    // Enumerate the 2d string "map", filter to the '#'s and make a Vec of all of them
    let tree_vec: Vec<_> = input
        .lines()
        .enumerate()
        .flat_map(|(y, l)| {
            l.chars()
                .enumerate()
                .filter(|(_, c)| *c == '#')
                .map(move |(x, _)| Point2i::new(x as i64, y as i64))
        })
        .collect();
    // Put them into a BTreeSet for quick lookup
    let tree_set = BTreeSet::from_iter(tree_vec.iter().cloned());

    let mut axis_aligned_squares = 0;
    let mut total_squares = 0;

    for (start_i, start_point) in tree_vec.iter().enumerate() {
        for second_point in &tree_vec[start_i..tree_vec.len()] {
            // Make sure the second point is to the right of the start
            // (Due to the insertion order it is guaranteed to be at the same or higher y)
            if second_point.x <= start_point.x {
                continue;
            }

            let dx = second_point.x - start_point.x;
            let dy = second_point.y - start_point.y;

            if tree_set.contains(&Point2i::new(start_point.x + dx, start_point.y + dy))
                && tree_set.contains(&Point2i::new(
                    start_point.x + dx - dy,
                    start_point.y + dy + dx,
                ))
                && tree_set.contains(&Point2i::new(start_point.x - dy, start_point.y + dx))
            {
                total_squares += 1;

                if dx == 0 || dy == 0 {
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
