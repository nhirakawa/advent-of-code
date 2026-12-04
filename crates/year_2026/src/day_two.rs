use anyhow::anyhow;
use std::str::FromStr;

pub fn part_one(input: &str) -> anyhow::Result<impl ToString> {
    let colors = Colors::from_str(input)?;
    Ok(colors.distance())
}

pub fn part_two(_input: &str) -> anyhow::Result<impl ToString> {
    Err::<usize, _>(anyhow!("Not implemented"))
}

#[derive(Debug, Clone)]
struct Colors(Vec<Color>);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_color_distance() {
        assert_eq!(Color::Violet.distance(&Color::Violet), 6);
        assert_eq!(Color::Violet.distance(&Color::Red), 1);
    }
}
