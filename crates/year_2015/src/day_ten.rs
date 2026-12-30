#![expect(clippy::unwrap_used, reason = "TODO(debt) - replace unwrap with ? or expect")]

use anyhow::bail;

pub fn part_one(input: &str) -> anyhow::Result<impl ToString> {
    let mut result = input.to_string();

    for _ in 0..40 {
        result = say(&result)?;
    }

    Ok(result.len())
}

pub fn part_two(input: &str) -> anyhow::Result<impl ToString> {
    let mut result = input.to_string();

    for _ in 0..50 {
        result = say(&result)?;
    }

    Ok(result.len())
}

fn say(s: &str) -> anyhow::Result<String> {
    if s.is_empty() {
        bail!("Empty string")
    }

    let mut result = String::new();

    let mut current = s.chars().next().unwrap();
    let mut count = 1;

    for c in s.chars().skip(1) {
        if c == current {
            count += 1;
        } else {
            result.push_str(&count.to_string());
            result.push(current);

            current = c;
            count = 1;
        }
    }

    result.push_str(&count.to_string());
    result.push(current);

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_say() {
        assert_eq!(say("1").unwrap(), "11");
        assert_eq!(say("11").unwrap(), "21");
        assert_eq!(say("21").unwrap(), "1211");
        assert_eq!(say("1211").unwrap(), "111221");
        assert_eq!(say("111221").unwrap(), "312211");
    }
}
