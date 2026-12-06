use regex::{Captures, regex};
use std::collections::{BTreeSet, VecDeque};
use std::num::ParseIntError;

use crate::runner;

runner!(2026, 05);

enum Button<'a> {
    Number(usize),
    Multiply(usize),
    Divide(usize),
    Replace(&'a str, &'a str),
    Octal,
    BackSpace,
}

fn dec_as_oct(i: usize) -> usize {
    (i / (8 * 8 * 8 * 8) % 8) * 10_000
        + (i / (8 * 8 * 8) % 8) * 1_000
        + (i / (8 * 8)) % 8 * 100
        + (i / 8 % 8) * 10
        + i % 8
}

impl<'a> Button<'a> {
    pub fn apply(self: &'a Self, value: usize) -> usize {
        match self {
            Button::Number(n) => value * 10 + n,
            Button::Multiply(f) => value * f,
            Button::Divide(d) => value / d,
            Button::Replace(from, to) => value.to_string().replace(from, to).parse().unwrap(),
            Button::Octal => dec_as_oct(value),
            Button::BackSpace => value / 10,
        }
    }
}

impl<'a> TryFrom<Captures<'a>> for Button<'a> {
    type Error = ParseIntError;
    fn try_from(capture: Captures<'a>) -> Result<Self, Self::Error> {
        if let Some(number) = capture.get(1) {
            let number = number.as_str().parse()?;
            return Ok(Button::Number(number));
        }
        if let Some(multiplier) = capture.get(2) {
            let factor = multiplier.as_str().parse()?;
            return Ok(Button::Multiply(factor));
        }
        if let Some(divisor) = capture.get(3) {
            let divisor = divisor.as_str().parse()?;
            return Ok(Button::Divide(divisor));
        }
        if let Some(from) = capture.get(4)
            && let Some(to) = capture.get(5)
        {
            return Ok(Button::Replace(from.as_str(), to.as_str()));
        }
        if capture.get(6).is_some() {
            Ok(Button::Octal)
        } else {
            Ok(Button::BackSpace)
        }
    }
}

type ParsedData<'a> = Vec<Button<'a>>;
fn parse(input: &str) -> Result<ParsedData<'_>, ParseIntError> {
    let re = regex!(r"\[(?:(\d)|(?:\*(\d))|(?:\/(\d))|(?:(\d)->(\d))|(oct)|(bksp))\]");

    re.captures_iter(input)
        .map(|c| c.try_into())
        .collect::<Result<_, _>>()
}

fn test_buttons(
    buttons: &ParsedData<'_>,
    current_num: usize,
    depth: u64,
    seen: &mut BTreeSet<usize>,
) {
    seen.insert(current_num);

    if depth == 0 {
        return;
    }

    for button in buttons {
        let next_num = button.apply(current_num);
        test_buttons(buttons, next_num, depth - 1, seen);
    }
}

fn part1(data: &ParsedData) -> usize {
    let mut seen = BTreeSet::new();
    test_buttons(data, 0, 3, &mut seen);
    seen.iter().sum()
}

fn part2(buttons: &ParsedData) -> usize {
    let mut to_search = VecDeque::new();
    let mut seen = [false; 10_000];

    to_search.push_back(0);
    seen[0] = true;

    while let Some(current_num) = to_search.pop_front() {
        for button in buttons {
            let next_num = button.apply(current_num);

            if next_num < 10_000 && !seen[next_num] {
                seen[next_num] = true;

                to_search.push_back(next_num);
            }
        }
    }

    seen.into_iter()
        .enumerate()
        .filter_map(|(i, b)| b.then_some(i))
        .sum()
}
