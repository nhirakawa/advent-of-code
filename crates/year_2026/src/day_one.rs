use anyhow::anyhow;
use itertools::Itertools;
use std::collections::HashMap;

pub fn part_one(input: &str) -> anyhow::Result<impl ToString> {
    let integers = integers(input)?;

    let mut counts = HashMap::new();

    for integer in integers {
        counts.entry(integer).and_modify(|v| *v += 1).or_insert(1);
    }

    let product: u64 = counts
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .rev()
        .take(3)
        .map(|(key, _)| key)
        .product();

    Ok(product)
}

pub fn part_two(input: &str) -> anyhow::Result<impl ToString> {
    let integers = integers(input)?;

    let mut counts = HashMap::new();

    for integer in integers {
        counts.entry(integer).and_modify(|v| *v += 1).or_insert(1);
    }

    let product: u64 = counts
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .take(3)
        .map(|(key, _)| key)
        .product();

    Ok(product)
}

fn integers(s: &str) -> anyhow::Result<Vec<u64>> {
    let mut integers = Vec::new();
    for line in s.lines() {
        let integer = line.parse::<u64>()?;
        integers.push(integer);
    }
    Ok(integers)
}
