#[macro_export]
macro_rules! runner {
    ($year:expr, $day:expr) => {
        pub const YEAR: usize = $year;
        pub const DAY: usize = $day;

        pub fn run(
            input: &str,
            iterations: u32,
        ) -> crate::util::DynResult<crate::util::solver::Solution> {
            let parse_start = std::time::Instant::now();
            let mut parsed_data = parse(input)?;
            for _ in 0..(iterations - 1) {
                parsed_data = parse(input)?;
            }
            let parse_duration = parse_start.elapsed();

            let part1_start = std::time::Instant::now();
            let mut part1_answer = part1(&parsed_data).to_string();
            for _ in 0..(iterations - 1) {
                part1_answer = part1(&parsed_data).to_string();
            }
            let part1_duration = part1_start.elapsed();

            let part2_start = std::time::Instant::now();
            let mut part2_answer = part2(&parsed_data).to_string();
            for _ in 0..(iterations - 1) {
                part2_answer = part2(&parsed_data).to_string();
            }
            let part2_duration = part2_start.elapsed();

            return Ok(crate::util::solver::Solution {
                year: YEAR,
                day: DAY,

                part1_answer,
                part2_answer,
                parse_duration: parse_duration / iterations,
                part1_duration: part1_duration / iterations,
                part2_duration: part2_duration / iterations,
            });
        }
    };
}
