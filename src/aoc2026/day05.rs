use regex::{Captures, regex};
use std::collections::BTreeSet;
use std::num::ParseIntError;

use crate::runner;

runner!(2026, 05);

enum Button<'a> {
    Number(u64),
    Multiply(u64),
    Divide(u64),
    Replace(&'a str, &'a str),
    Octal,
    BackSpace,
}

impl<'a> Button<'a> {
    pub fn apply(self: &'a Self, value: u64) -> u64 {
        match self {
            Button::Number(n) => value * 10 + n,
            Button::Multiply(f) => value * f,
            Button::Divide(d) => value / d,
            Button::Replace(from, to) => value.to_string().replace(from, to).parse().unwrap(),
            Button::Octal => format!("{value:o}").parse().unwrap(),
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

fn test_buttons(buttons: &ParsedData<'_>, current_num: u64, depth: u64, seen: &mut BTreeSet<u64>) {
    seen.insert(current_num);

    if depth == 0 {
        return;
    }

    for button in buttons {
        let next_num = button.apply(current_num);
        test_buttons(buttons, next_num, depth - 1, seen);
    }
}

fn part1(data: &ParsedData) -> u64 {
    let mut seen = BTreeSet::new();
    test_buttons(data, 0, 3, &mut seen);
    seen.iter().sum()
}

fn test_buttons_2(buttons: &ParsedData<'_>, current_num: u64, seen: &mut BTreeSet<u64>) {
    if current_num >= 10_000 || seen.contains(&current_num) {
        return;
    }

    seen.insert(current_num);

    for button in buttons {
        let next_num = button.apply(current_num);
        test_buttons_2(buttons, next_num, seen);
    }
}

fn part2(data: &ParsedData) -> u64 {
    let mut seen = BTreeSet::new();
    test_buttons_2(data, 0, &mut seen);
    seen.iter().sum()
}
