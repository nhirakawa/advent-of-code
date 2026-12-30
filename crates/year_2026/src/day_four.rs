use anyhow::{Context, anyhow};
use std::fmt::{Display, Formatter};
use std::str::FromStr;

pub fn part_one(input: &str) -> anyhow::Result<impl ToString> {
    let barcodes = parse(input)?;

    let mut sum = 0;

    for barcode in barcodes {
        sum += barcode
            .min_instructions()
            .with_context(|| format!("Could not find minimum instructions for {barcode}"))?;
    }

    Ok(sum)
}

pub fn part_two(input: &str) -> anyhow::Result<impl ToString> {
    let barcodes = parse(input)?;

    let barcode = barcodes.into_iter().flatten().collect::<Barcode>();

    barcode.min_instructions()
}

fn parse(i: &str) -> anyhow::Result<Vec<Barcode>> {
    i.lines()
        .map(Barcode::from_str)
        .collect::<Result<Vec<_>, _>>()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BarcodeColor {
    Unknown,
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

/// A barcode - either partial or full
struct Barcode(Vec<BarcodeColor>);

enum MatchResult {
    Match,
    MatchWithReplacement(Barcode),
    NoMatch,
    Error(anyhow::Error),
}

impl TryFrom<char> for BarcodeColor {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '?' => Ok(BarcodeColor::Unknown),
            'r' => Ok(BarcodeColor::Red),
            'o' => Ok(BarcodeColor::Orange),
            'y' => Ok(BarcodeColor::Yellow),
            'g' => Ok(BarcodeColor::Green),
            'b' => Ok(BarcodeColor::Blue),
            'v' => Ok(BarcodeColor::Violet),
            _ => Err(anyhow!("Invalid bar code color: {value}")),
        }
    }
}

impl Display for BarcodeColor {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            BarcodeColor::Unknown => '?',
            BarcodeColor::Red => 'r',
            BarcodeColor::Orange => 'o',
            BarcodeColor::Yellow => 'y',
            BarcodeColor::Green => 'g',
            BarcodeColor::Blue => 'b',
            BarcodeColor::Violet => 'v',
        };
        write!(f, "{c}")
    }
}

impl Barcode {
    fn chunks(&self, n: usize) -> impl Iterator<Item = Barcode> + '_ {
        self.0.chunks(n).map(|c| c.iter().copied().collect())
    }

    fn min_instructions(&self) -> anyhow::Result<usize> {
        for n in 1..self.0.len() {
            if self.matches_chunks(n)? {
                return Ok(n);
            }
        }

        Ok(self.0.len())
    }

    // TODO(style) - make this a proper enum
    /// Returns true if all chunks of size n are matches
    ///
    /// Example: true for `?rv` with size 2 (with `vr`, `v`)
    fn matches_chunks(&self, n: usize) -> anyhow::Result<bool> {
        let mut chunks = self.chunks(n);

        let mut current = chunks.next().ok_or(anyhow!("No first chunk"))?;

        for next in chunks {
            let match_result = current.matches(&next);
            match match_result {
                MatchResult::Match => {}
                MatchResult::MatchWithReplacement(replacement) => {
                    current = replacement;
                }
                MatchResult::NoMatch => {
                    return Ok(false);
                }
                MatchResult::Error(e) => {
                    return Err(e);
                }
            }
        }

        Ok(true)
    }

    fn matches(&self, other: &Self) -> MatchResult {
        if self.0.len() < other.0.len() {
            return MatchResult::Error(anyhow!("{other} is longer than {self}"));
        }

        let mut updated = Vec::new();
        let mut needs_replacement = false;

        for (first, second) in self.0.iter().zip(other.0.iter()) {
            if first == second || matches!(second, BarcodeColor::Unknown) {
                updated.push(*first);
            } else if matches!(first, BarcodeColor::Unknown) {
                needs_replacement = true;
                updated.push(*second);
            } else {
                return MatchResult::NoMatch;
            }
        }

        if needs_replacement {
            MatchResult::MatchWithReplacement(Barcode(updated))
        } else {
            MatchResult::Match
        }
    }
}

impl FromStr for Barcode {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.chars()
            .map(|s| BarcodeColor::try_from(s).with_context(|| format!("Invalid barcode color: {s}")))
            .collect::<Result<_, _>>()
    }
}

impl Display for Barcode {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        for color in &self.0 {
            write!(f, "{color}")?;
        }
        Ok(())
    }
}

impl FromIterator<BarcodeColor> for Barcode {
    fn from_iter<I: IntoIterator<Item = BarcodeColor>>(iter: I) -> Self {
        Barcode(iter.into_iter().collect())
    }
}

impl IntoIterator for Barcode {
    type Item = BarcodeColor;
    type IntoIter = std::vec::IntoIter<BarcodeColor>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

impl<'a> IntoIterator for &'a Barcode {
    type Item = BarcodeColor;
    type IntoIter = std::iter::Copied<std::slice::Iter<'a, BarcodeColor>>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter().copied()
    }
}

#[cfg(test)]
mod tests {
    use asserting::prelude::*;
    use super::*;

    fn barcode(s: &str) -> Barcode {
        s.parse().unwrap()
    }

    #[test]
    fn test_barcode_matches() {
        assert!(matches!(
            barcode("roy").matches(&barcode("roy")),
            MatchResult::Match
        ));
        assert!(matches!(
            barcode("r?y").matches(&barcode("roy")),
            MatchResult::MatchWithReplacement(b) if b.to_string() == "roy"
        ));
        assert!(matches!(
            barcode("???").matches(&barcode("gbv")),
            MatchResult::MatchWithReplacement(b) if b.to_string() == "gbv"
        ));
        assert!(matches!(
            barcode("rgy").matches(&barcode("roy")),
            MatchResult::NoMatch
        ));
        assert!(matches!(
            barcode("roy").matches(&barcode("?oy")),
            MatchResult::Match
        ));
        assert!(matches!(
            barcode("royg").matches(&barcode("roy")),
            MatchResult::Match
        ));
        assert!(matches!(
            barcode("royg").matches(&barcode("rg")),
            MatchResult::NoMatch
        ));
        assert!(matches!(
            barcode("roy").matches(&barcode("royg")),
            MatchResult::Error(_)
        ));
    }

    #[test]
    fn test_barcode_matches_chunks() {
        assert!(barcode("rvrv").matches_chunks(2).unwrap());
        assert!(!barcode("rvro").matches_chunks(2).unwrap());
        assert!(barcode("?vrv").matches_chunks(2).unwrap());
        assert!(barcode("?rv").matches_chunks(2).unwrap());
        assert!(barcode("rv?v").matches_chunks(2).unwrap());
        assert_that!(barcode("").matches_chunks(1)).is_err();
    }
}
