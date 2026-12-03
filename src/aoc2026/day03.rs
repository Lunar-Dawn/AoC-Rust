use crate::runner;
use crate::util::DynResult;
use crate::util::grid::{Grid, VectorGrid};

runner!();

#[derive(Copy, Clone, Eq, PartialEq)]
enum PositionContent {
    Empty,
    Tree,
}
impl From<char> for PositionContent {
    fn from(c: char) -> Self {
        match c {
            '.' => PositionContent::Empty,
            _ => PositionContent::Tree,
        }
    }
}

type ParsedData = VectorGrid<PositionContent>;
fn parse(input: &str) -> DynResult<ParsedData> {
    let data = input
        .lines()
        .map(|l| l.chars().map(|c| c.into()).collect())
        .collect();

    Ok(VectorGrid::from_2d_vec(data))
}

fn part1(map: &ParsedData) -> u64 {
    let mut num_squares = 0;

    // Find the top left tree
    for x_left in 0..map.width() as i64 {
        for y_top in 0..map.height() as i64 {
            if map.get_xy(x_left, y_top) != Some(&PositionContent::Tree) {
                continue;
            }

            // Follow the diagonal down and right
            for i in 1.. {
                let x_right = x_left + i;
                let y_bottom = y_top + i;

                // Check if the opposing corner is a tree
                match map.get_xy(x_right, y_bottom) {
                    None => break,
                    Some(PositionContent::Empty) => continue,
                    Some(PositionContent::Tree) => (),
                }

                // Check the other corners
                if map.get_xy(x_left, y_bottom) == Some(&PositionContent::Tree)
                    && map.get_xy(x_right, y_top) == Some(&PositionContent::Tree)
                {
                    num_squares += 1;
                }
            }
        }
    }

    num_squares
}
fn part2(map: &ParsedData) -> u64 {
    let mut num_squares = 0;

    // Find the top left tree, just like part 1
    for x in 0..map.width() as i64 {
        for y in 0..map.height() as i64 {
            if map.get_xy(x, y) != Some(&PositionContent::Tree) {
                continue;
            }

            // Scan the diagonal slice, including the top-right diagonal but not the bottom-right diagonal
            // for a starting second corner.
            //
            //     #
            //    ##
            //   ###
            //  ####
            // x####
            //   ###
            //    ##
            //     #

            for x_diff in 1..(map.width() as i64 - x) {
                for y_diff in (-x_diff)..x_diff {
                    // Check each of the corners with some hard to follow maths
                    if map.get_xy(x + x_diff, y + y_diff) == Some(&PositionContent::Tree)
                        && map.get_xy(x + x_diff - y_diff, y + y_diff + x_diff)
                            == Some(&PositionContent::Tree)
                        && map.get_xy(x - y_diff, y + x_diff) == Some(&PositionContent::Tree)
                    {
                        num_squares += 1;
                    }
                }
            }
        }
    }

    num_squares
}
