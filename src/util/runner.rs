#[macro_export]
macro_rules! runner {
    ($year:expr, $day:expr) => {
        pub const YEAR: usize = $year;
        pub const DAY: usize = $day;

        pub fn run(input: &str) -> crate::util::DynResult<crate::util::solver::Solution> {
            let parse_start = std::time::Instant::now();
            let parsed_data = parse(input)?;
            let parse_duration = parse_start.elapsed();

            let part1_start = std::time::Instant::now();
            let part1_answer = part1(&parsed_data).to_string();
            let part1_duration = part1_start.elapsed();

            let part2_start = std::time::Instant::now();
            let part2_answer = part2(&parsed_data).to_string();
            let part2_duration = part2_start.elapsed();

            return Ok(crate::util::solver::Solution {
                year: YEAR,
                day: DAY,

                part1_answer,
                part2_answer,
                parse_duration,
                part1_duration,
                part2_duration,
            });
        }
    };
}
