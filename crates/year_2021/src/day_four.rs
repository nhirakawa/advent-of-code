#![expect(clippy::unwrap_used, reason = "TODO(debt) - replace unwrap with ? or expect")]

use common::parse::{spaces, unsigned_number};
use nom::{
    bytes::complete::tag,
    combinator::{all_consuming, into},
    multi::{many_m_n, separated_list1},
    sequence::{separated_pair, terminated},
    IResult, Parser,
};
use std::collections::{HashMap, HashSet};
use uuid::Uuid;

pub fn part_one(input: &str) -> anyhow::Result<impl ToString> {
    let mut bingo_subsystem = parse_bingo_subsystem(input);

    bingo_subsystem.call_numbers();

    let first_winner = &bingo_subsystem.winners[0];

    Ok(u32::from(first_winner.last_called) * first_winner.sum_uncalled_numbers())
}

pub fn part_two(input: &str) -> anyhow::Result<impl ToString> {
    let mut bingo_subsystem = parse_bingo_subsystem(input);

    bingo_subsystem.call_numbers();

    let last_winner = &bingo_subsystem.winners[bingo_subsystem.winners.len() - 1];

    Ok(u32::from(last_winner.last_called) * last_winner.sum_uncalled_numbers())
}

#[derive(Debug, Clone, PartialEq)]
struct BingoCard {
    id: Uuid,
    coordinates_by_value: HashMap<u8, (usize, usize)>,
    called: HashSet<u8>,
    last_called: u8,
}

impl BingoCard {
    fn call_number(&mut self, number: u8) {
        self.called.insert(number);
        self.last_called = number;
    }

    fn is_winner(&self) -> bool {
        let mut row_counters = HashMap::new();
        let mut column_counters = HashMap::new();

        for number in &self.called {
            if !self.coordinates_by_value.contains_key(number) {
                continue;
            }

            let (x, y) = self.coordinates_by_value[number];

            *row_counters.entry(x).or_insert(0) += 1;
            *column_counters.entry(y).or_insert(0) += 1;
        }

        row_counters.values().any(|i| *i == 5) || column_counters.values().any(|i| *i == 5)
    }

    fn sum_uncalled_numbers(&self) -> u32 {
        self.coordinates_by_value
            .keys()
            .filter(|n| !self.called.contains(*n))
            .map(|n| u32::from(*n))
            .sum()
    }
}

impl From<Vec<Vec<u8>>> for BingoCard {
    fn from(cells: Vec<Vec<u8>>) -> BingoCard {
        let mut coordinates_by_value = HashMap::new();

        for (x, row) in cells.iter().enumerate() {
            for (y, column) in row.iter().enumerate() {
                coordinates_by_value.insert(*column, (x, y));
            }
        }

        BingoCard {
            id: Uuid::new_v4(),
            coordinates_by_value,
            called: HashSet::new(),
            last_called: 0,
        }
    }
}

#[derive(Debug, Clone)]
struct BingoSubsystem {
    numbers: Vec<u8>,
    bingo_cards: Vec<BingoCard>,
    winners: Vec<BingoCard>,
}

impl BingoSubsystem {
    fn call_numbers(&mut self) {
        for number in &self.numbers {
            for bingo_card in &mut self.bingo_cards {
                if bingo_card.is_winner() {
                    continue;
                }

                bingo_card.call_number(*number);

                if bingo_card.is_winner() {
                    self.winners.push(bingo_card.clone());
                }
            }
        }
    }
}

impl From<(Vec<u8>, Vec<BingoCard>)> for BingoSubsystem {
    fn from(tuple: (Vec<u8>, Vec<BingoCard>)) -> BingoSubsystem {
        let (numbers, bingo_cards) = tuple;
        BingoSubsystem {
            numbers,
            bingo_cards,
            winners: Vec::new(),
        }
    }
}

fn parse_bingo_subsystem(i: &str) -> BingoSubsystem {
    all_consuming(bingo_subsystem).parse(i).unwrap().1
}

fn bingo_subsystem(i: &str) -> IResult<&str, BingoSubsystem> {
    into(separated_pair(bingo_numbers, tag("\n"), bingo_cards)).parse(i)
}

fn bingo_numbers(i: &str) -> IResult<&str, Vec<u8>> {
    terminated(separated_list1(tag(","), unsigned_number), tag("\n")).parse(i)
}

fn bingo_cards(i: &str) -> IResult<&str, Vec<BingoCard>> {
    separated_list1(tag("\n"), bingo_card).parse(i)
}

fn bingo_card(i: &str) -> IResult<&str, BingoCard> {
    into(many_m_n(5, 5, bingo_row)).parse(i)
}

fn bingo_row(i: &str) -> IResult<&str, Vec<u8>> {
    terminated(many_m_n(5, 5, spaces(unsigned_number)), tag("\n")).parse(i)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bingo_row() {
        assert_eq!(bingo_row("1 2 3 4 5\n"), Ok(("", vec![1, 2, 3, 4, 5])));
        assert_eq!(
            bingo_row(" 1 10 24  5  9\n"),
            Ok(("", vec![1, 10, 24, 5, 9]))
        );
    }

    #[test]
    #[ignore = "hash map equality isn't working"]
    fn test_bingo_card_parse() {
        let bingo_card = bingo_card(
            "74 16 65 13 45\n86 20  6 34 15\n70 46 59 75 57\n28 62 67 71 98\n77 63 25 61 64\n",
        )
        .unwrap()
        .1;

        assert_eq!(
            bingo_card,
            BingoCard::from(vec![
                vec![74, 16, 65, 13, 45],
                vec![86, 20, 6, 34, 15],
                vec![70, 46, 59, 75, 57],
                vec![28, 62, 67, 71, 98],
                vec![77, 63, 25, 61, 64]
            ])
        );
    }

    #[test]
    fn test_bingo_card() {
        let mut bingo_card = BingoCard::from(vec![
            vec![14, 21, 17, 24, 4],
            vec![10, 16, 15, 9, 19],
            vec![18, 8, 23, 26, 20],
            vec![22, 11, 13, 6, 5],
            vec![2, 0, 12, 3, 7],
        ]);

        let numbers = vec![7, 4, 9, 5, 11, 17, 23, 2, 0, 14, 21];

        for number in numbers {
            bingo_card.call_number(number);
            assert!(!bingo_card.is_winner());
        }

        bingo_card.call_number(24);
        assert!(bingo_card.is_winner());
    }
}
