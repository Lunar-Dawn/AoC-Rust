use std::error::Error;
use std::fmt::{Debug, Display, Formatter};

use crate::runner;

runner!(2026, 04);

// Could be worth making a macro for these minimal error types.
#[derive(Debug)]
struct InvalidColour {
    character: char,
}
impl Display for InvalidColour {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "Invalid colour char '{}'", self.character)
    }
}
impl Error for InvalidColour {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BarcodeColour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
fn char_to_colour(c: char) -> Result<Option<BarcodeColour>, InvalidColour> {
    match c {
        'r' => Ok(Some(BarcodeColour::Red)),
        'o' => Ok(Some(BarcodeColour::Orange)),
        'y' => Ok(Some(BarcodeColour::Yellow)),
        'g' => Ok(Some(BarcodeColour::Green)),
        'b' => Ok(Some(BarcodeColour::Blue)),
        'v' => Ok(Some(BarcodeColour::Violet)),
        '?' => Ok(None),
        _ => Err(InvalidColour { character: c }),
    }
}

type Barcode = Vec<Option<BarcodeColour>>;
type ParsedData = Vec<Barcode>;
fn parse(input: &str) -> Result<ParsedData, InvalidColour> {
    input
        .lines()
        .map(|l| l.chars().map(char_to_colour).collect())
        .collect()
}

/// Check if an instruction string of the provided length can print a matching barcode.
/// Effectively done by checking if each nth character in each attempt_len "chunk" is either
/// the same specific colour or the wildcard '?'. If not then the printer would need to print
/// different colours at the same offset which is impossible.
fn test_instruction_len(barcode: &Barcode, attempt_len: usize) -> bool {
    for char_offset in 0..attempt_len {
        let mut guess_colour = None;

        for barcode_colour in barcode.iter().skip(char_offset).step_by(attempt_len) {
            if barcode_colour.is_none() {
                continue;
            }

            if guess_colour.is_none() {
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
fn barcode_cost(barcode: &Barcode) -> u64 {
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
