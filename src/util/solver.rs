use std::collections::BTreeMap;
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

pub type Solver = fn(&str) -> DynResult<Solution>;
pub type YearSolvers = BTreeMap<usize, Solver>;
