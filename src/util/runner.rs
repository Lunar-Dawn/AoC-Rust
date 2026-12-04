#[macro_export]
macro_rules! runner {
    () => {
        use std::time::{Duration, Instant};

        pub fn run(input: &str) -> (String, String, Duration, Duration, Duration) {
            let parse_start = Instant::now();
            let parsed = match parse(input) {
                Ok(parsed) => parsed,
                Err(error) => {
                    let ret = format!("Parsing Error: {error}");
                    return (
                        ret,
                        String::new(),
                        Duration::new(0, 0),
                        Duration::new(0, 0),
                        Duration::new(0, 0),
                    );
                }
            };
            let parse_duration = parse_start.elapsed();

            let part1_start = Instant::now();
            let part1_answer = part1(&parsed).to_string();
            let part1_duration = part1_start.elapsed();

            let part2_start = Instant::now();
            let part2_answer = part2(&parsed).to_string();
            let part2_duration = part2_start.elapsed();

            return (
                part1_answer,
                part2_answer,
                parse_duration,
                part1_duration,
                part2_duration,
            );
        }
    };
}
