use std::collections::BTreeMap;
use std::fmt::Display;
use std::time::Duration;

use crate::util::DynResult;

pub struct Solution {
    pub year: usize,
    pub day: usize,

    pub part1_answer: String,
    pub part2_answer: String,

    pub parse_duration: Duration,
    pub part1_duration: Duration,
    pub part2_duration: Duration,
}
impl Solution {
    pub fn total_duration(&self) -> Duration {
        self.parse_duration + self.part1_duration + self.part2_duration
    }
}
impl Display for Solution {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f,
            "Year {}, Day {:02}:\n Time taken: {:.4} ms (Parse {:.4} ms, Part 1: {:.4} ms, Part 2: {:.4} ms)\n  Part 1: {}\n  Part 2: {}",
            self.year,
            self.day,
            self.total_duration().as_secs_f64() * 1000.0,
            self.parse_duration.as_secs_f64() * 1000.0,
            self.part1_duration.as_secs_f64() * 1000.0,
            self.part2_duration.as_secs_f64() * 1000.0,
            self.part1_answer,
            self.part2_answer
        )
    }
}

pub type Solver = fn(&str, u32) -> DynResult<Solution>;
pub type YearSolvers = BTreeMap<usize, Solver>;
