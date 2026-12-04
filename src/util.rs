use std::collections::BTreeMap;
use std::time::Duration;

mod runner;
mod year;

pub mod grid;
mod impl_operators;
pub mod point2i;
pub mod vec2i;

mod dyn_result;
pub mod lists;
pub mod numeric;
pub mod parse;
pub mod pathfinding;
pub mod threads;

pub use dyn_result::DynResult;
pub type Solution = fn(&str) -> (String, String, Duration, Duration, Duration);
pub type YearSolutions = BTreeMap<usize, Solution>;
