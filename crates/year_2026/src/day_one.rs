use itertools::Itertools;
use std::collections::HashMap;

pub fn part_one(input: &str) -> anyhow::Result<impl ToString> {
    let integers = integers(input)?;

    Ok(find_ids(integers, Order::Descending))
}

pub fn part_two(input: &str) -> anyhow::Result<impl ToString> {
    let integers = integers(input)?;
    Ok(find_ids(integers, Order::Ascending))
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Order {
    Ascending,
    Descending,
}

fn find_ids(integers: Vec<u64>, order: Order) -> u64 {
    let mut counts = HashMap::new();

    for integer in integers {
        counts.entry(integer).and_modify(|v| *v += 1).or_insert(1);
    }

    counts
        .into_iter()
        .sorted_by_key(|(_, count)| {
            if order == Order::Ascending {
                *count
            } else {
                -*count
            }
        })
        .take(3)
        .map(|(key, _)| key)
        .product()
}

fn integers(s: &str) -> anyhow::Result<Vec<u64>> {
    let mut integers = Vec::new();
    for line in s.lines() {
        let integer = line.parse::<u64>()?;
        integers.push(integer);
    }
    Ok(integers)
}
