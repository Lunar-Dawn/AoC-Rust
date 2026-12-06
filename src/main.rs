use std::collections::BTreeMap;
use std::fs::read_to_string;
use std::io::ErrorKind;
use std::process;

use aoc_rust::util::solver::Solver;
use aoc_rust::util::solver::YearSolvers;

const ITERATIONS: u32 = 1;

fn main() {
    let years = BTreeMap::from([
        (2023, aoc_rust::aoc2023::solutions()),
        (2024, aoc_rust::aoc2024::solutions()),
        (2025, aoc_rust::aoc2025::solutions()),
        (2026, aoc_rust::aoc2026::solutions()),
    ]);

    let args: Vec<String> = std::env::args().collect();

    let requested_year = args.get(1).map(|year_str| match year_str.parse::<usize>() {
        Ok(year) => year,
        Err(_) => {
            println!("Cannot parse year: {}", year_str);
            process::exit(1)
        }
    });

    let requested_day = args.get(2).map(|day_str| match day_str.parse::<usize>() {
        Ok(day) => day,
        Err(_) => {
            println!("Cannot parse day: {}", day_str);
            process::exit(1)
        }
    });

    if let Some(requested_year) = requested_year {
        let Some(year) = years.get(&requested_year) else {
            println!("Could not find year: {}", requested_year);
            process::exit(1);
        };

        if let Some(requested_day) = requested_day {
            let Some(runner) = year.get(&requested_day) else {
                println!("Could not find day: {}", requested_day);
                process::exit(1);
            };
            run_day(requested_year, requested_day, *runner, ITERATIONS);
        } else {
            run_all_in_year(requested_year, year, ITERATIONS)
        }
    } else {
        for (year, solvers) in years.iter() {
            run_all_in_year(*year, solvers, ITERATIONS)
        }
    }
}

fn run_all_in_year(year: usize, solutions: &YearSolvers, iterations: u32) {
    for (day, solver) in solutions {
        run_day(year, *day, *solver, iterations);
    }
}
fn run_day(year: usize, day: usize, solver: Solver, iterations: u32) {
    let input_file_name = format!("./input/{year}/day{day:02}.txt");
    let input = match read_to_string(&input_file_name) {
        Ok(input) => input,
        Err(err) => {
            match err.kind() {
                ErrorKind::NotFound => eprintln!(
                    "File \"{}\" not found, you may need to run the download script.",
                    input_file_name
                ),
                _ => eprintln!("{}", err),
            };

            return;
        }
    };

    match solver(&input, iterations) {
        Ok(solution) => {
            assert_eq!(solution.year, year);
            assert_eq!(solution.day, day);
            println!("{}", solution);
        }
        Err(err) => {
            eprintln!(
                "Year {year}, Day {day:02}:\n Encountered error: \"{}\"",
                err
            );
        }
    }
}
