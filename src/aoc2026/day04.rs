use crate::runner;
use crate::util::DynResult;

runner!(2026, 04);

type ParsedData = Vec<Vec<char>>;
fn parse(input: &str) -> DynResult<ParsedData> {
    Ok(input.lines().map(|l| l.chars().collect()).collect())
}

/// Check of the provided instructions can print a matching barcode.
/// Will override any '?'s in the instruction string to encode requirements.
fn test_instruction_list(barcode: &Vec<char>, attempt: &mut Vec<char>) -> bool {
    for chunk in barcode.chunks(attempt.len()) {
        for (barcode_colour, attempt_colour) in chunk.iter().zip(attempt.iter_mut()) {
            if barcode_colour == &'?' {
                continue;
            }

            if attempt_colour == &'?' {
                *attempt_colour = *barcode_colour
            } else if attempt_colour != barcode_colour {
                return false;
            }
        }
    }

    true
}
/// How many instructions are needed to print a valid barcode fulfilling the label.
fn barcode_cost(barcode: &Vec<char>) -> u64 {
    let mut attempt = vec![];

    for attempt_len in 1.. {
        attempt.clear();
        attempt.resize(attempt_len, '?');

        if test_instruction_list(&barcode, &mut attempt) {
            return attempt_len as u64;
        }
    }

    // If you've somehow got here congrats!
    // Your barcode is ludicrously big
    unreachable!();
}

fn part1(barcodes: &ParsedData) -> u64 {
    barcodes.iter().map(|barcode| barcode_cost(barcode)).sum()
}
fn part2(barcodes: &ParsedData) -> u64 {
    let barcode: Vec<_> = barcodes.iter().flatten().cloned().collect();

    barcode_cost(&barcode)
}
