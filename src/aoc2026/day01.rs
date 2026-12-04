use crate::runner;
use crate::util::DynResult;
use crate::util::lists::instance_counts;

runner!(2026, 01);

type ParsedData = Vec<(u64, usize)>;
fn parse(input: &str) -> DynResult<ParsedData> {
    let ids: Vec<_> = input.lines().map(|l| l.parse()).collect::<Result<_, _>>()?;

    let count_map = instance_counts(ids.iter());

    let count_pairs = {
        let mut tmp = Vec::from_iter(count_map);
        tmp.sort_by_key(|(_, c)| std::cmp::Reverse(*c));
        tmp
    };

    Ok(count_pairs)
}

fn part1(counts: &ParsedData) -> u64 {
    counts.iter().take(3).map(|(id, _)| *id).product()
}
fn part2(counts: &ParsedData) -> u64 {
    counts.iter().rev().take(3).map(|(id, _)| *id).product()
}
