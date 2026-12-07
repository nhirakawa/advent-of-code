use anyhow::anyhow;
use itertools::Itertools;
use log::info;
use std::collections::HashMap;
use std::fmt::{Display, Formatter};
use std::str::FromStr;

pub fn part_one(input: &str) -> anyhow::Result<impl ToString> {
    let colors = Colors::from_str(input)?;
    Ok(colors.distance())
}

pub fn part_two(input: &str) -> anyhow::Result<impl ToString> {
    let colors = Colors::from_str(input)?.rearrange();
    info!("{colors}");
    Ok(colors.distance())
}

#[derive(Debug, Clone)]
struct Colors(Vec<Color>);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Colors {
    fn distance(&self) -> u64 {
        let mut distance = 0;
        let mut current = Color::Red;
        for color in &self.0 {
            distance += current.distance(color) as u64;
            current = color.clone();
        }
        distance
    }

    fn rearrange(&self) -> Self {
        let mut counts = HashMap::new();

        for color in &self.0 {
            counts.entry(color).and_modify(|c| *c += 1).or_insert(1);
        }

        let mut updated = Vec::new();

        for color in [
            Color::Red,
            Color::Violet,
            Color::Blue,
            Color::Green,
            Color::Yellow,
            Color::Orange,
        ] {
            let count = *counts.get(&color).unwrap_or(&0);
            for _ in 0..count {
                updated.push(color);
            }
        }

        Self(updated)
    }
}

impl FromStr for Colors {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut colors = Vec::new();

        for c in s.chars() {
            colors.push(Color::try_from(c)?);
        }

        Ok(Colors(colors))
    }
}

impl Display for Colors {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let s = self.0.iter().map(|c| format!("{c}")).join("");
        write!(f, "{s}")
    }
}

impl Color {
    fn value(&self) -> u8 {
        match self {
            Color::Red => 0,
            Color::Orange => 1,
            Color::Yellow => 2,
            Color::Green => 3,
            Color::Blue => 4,
            Color::Violet => 5,
        }
    }

    fn next(&self) -> Self {
        match self {
            Color::Red => Color::Orange,
            Color::Orange => Color::Yellow,
            Color::Yellow => Color::Green,
            Color::Green => Color::Blue,
            Color::Blue => Color::Violet,
            Color::Violet => Color::Red,
        }
    }

    fn distance(&self, other: &Self) -> u8 {
        let self_value = self.value();
        let other_value = other.value();

        if self_value == other_value {
            6
        } else {
            let mut distance = 0;
            let mut current = *self;
            while current != *other {
                current = current.next();
                distance += 1;
            }
            distance
        }
    }
}

impl TryFrom<char> for Color {
    type Error = anyhow::Error;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            _ => Err(anyhow!("Invalid color: {}", value)),
        }
    }
}

impl Display for Color {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        };

        write!(f, "{c}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_distance() {
        assert_eq!(Color::Violet.distance(&Color::Violet), 6);
        assert_eq!(Color::Violet.distance(&Color::Red), 1);
    }
}
