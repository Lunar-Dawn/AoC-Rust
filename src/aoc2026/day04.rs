use crate::runner;
use crate::util::DynResult;

runner!(2026, 04);

type ParsedData = Vec<Vec<char>>;
fn parse(input: &str) -> DynResult<ParsedData> {
    Ok(input.lines().map(|l| l.chars().collect()).collect())
}

/// Check if an instruction string of the provided length can print a matching barcode.
/// Effectively done by checking if each nth character in each attempt_len "chunk" is either
/// the same specific colour or the wildcard '?'. If not then the printer would need to print
/// different colours at the same offset which is impossible.
fn test_instruction_len(barcode: &Vec<char>, attempt_len: usize) -> bool {
    for char_offset in 0..attempt_len {
        let mut guess_colour = '?';

        for barcode_colour in barcode.iter().skip(char_offset).step_by(attempt_len) {
            if *barcode_colour == '?' {
                continue;
            }

            if guess_colour == '?' {
                guess_colour = *barcode_colour;
                continue;
            }

            if guess_colour != *barcode_colour {
                return false;
            }
        }
    }

    true
}
/// How many instructions are needed to print a valid barcode fulfilling the label.
fn barcode_cost(barcode: &Vec<char>) -> u64 {
    for attempt_len in 1.. {
        if test_instruction_len(&barcode, attempt_len) {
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
