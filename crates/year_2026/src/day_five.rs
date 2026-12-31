use anyhow::{Context, anyhow, bail, ensure};
use itertools::Itertools;
use std::collections::VecDeque;
use std::fmt::{Display, Formatter};

pub fn part_one(input: &str) -> anyhow::Result<impl ToString> {
    let operations = parse(input)?;
    let sum = bfs(&operations, EndCondition::InputLength)?;
    Ok(sum)
}

pub fn part_two(input: &str) -> anyhow::Result<impl ToString> {
    let operations = parse(input)?;
    let sum = bfs(&operations, EndCondition::OutputLength)?;
    Ok(sum)
}

enum EndCondition {
    /// The number of operations allowed
    InputLength,
    /// The number of output digits allowed
    OutputLength,
}

#[derive(Debug, Default)]
struct State {
    number: Number,
    path_length: u64,
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "Passing by value is easier to read at the call site"
)]
fn bfs(operations: &[Operation], end_condition: EndCondition) -> anyhow::Result<u64> {
    let mut seen = vec![false; 10_000];
    let mut queue = VecDeque::new();
    let start = State::default();
    seen[0] = true;
    queue.push_back(start);

    let mut sum = 0;

    while let Some(State {
        number,
        path_length,
    }) = queue.pop_front()
    {
        sum += number.0;

        if matches!(end_condition, EndCondition::InputLength) && path_length == 3 {
            // must terminate
            continue;
        }

        for operation in operations {
            let next = number.apply(*operation)?;

            if matches!(end_condition, EndCondition::OutputLength) && next.0 > 9999 {
                continue;
            }

            let index = usize::try_from(next.0)?;

            if !seen[index] {
                seen[index] = true;
                let state = State {
                    number: next,
                    path_length: path_length + 1,
                };
                queue.push_back(state);
            }
        }
    }

    Ok(sum)
}

fn parse(input: &str) -> anyhow::Result<Vec<Operation>> {
    let tokens = input.split_whitespace().collect_vec();

    let mut operations = Vec::new();

    for token in tokens {
        let operation =
            parse_operation(token).with_context(|| format!("Invalid operation: {token}"))?;
        operations.push(operation);
    }

    ensure!(!operations.is_empty(), "No operations were parsed");

    Ok(operations)
}

fn parse_operation(token: &str) -> anyhow::Result<Operation> {
    let inner = token
        .strip_prefix('[')
        .and_then(|inner| inner.strip_suffix(']'))
        .context("Expected the operation to be wrapped in [ ]")?;

    if let Some(digit) = inner.strip_prefix('*') {
        return Ok(Operation::Multiply(parse_digit(digit)?));
    }
    if let Some(digit) = inner.strip_prefix('/') {
        return Ok(Operation::Divide(parse_digit(digit)?));
    }
    if let Some((from, to)) = inner.split_once("->") {
        return Ok(Operation::Replace(parse_digit(from)?, parse_digit(to)?));
    }
    match inner {
        "oct" => Ok(Operation::Octal),
        "bksp" => Ok(Operation::Backspace),
        _ => parse_digit(inner).map(Operation::Append),
    }
}

fn parse_digit(token: &str) -> anyhow::Result<u8> {
    match token.as_bytes() {
        &[digit] if digit.is_ascii_digit() => Ok(digit - b'0'),
        _ => bail!("Expected a single digit, found \"{token}\""),
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Operation {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Display for Operation {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Operation::Append(digit) => {
                write!(f, "[{digit}]")
            }
            Operation::Multiply(digit) => {
                write!(f, "[*{digit}]")
            }
            Operation::Divide(digit) => {
                write!(f, "[/{digit}]")
            }
            Operation::Replace(from, to) => {
                write!(f, "[{from}->{to}]")
            }
            Operation::Octal => {
                write!(f, "[oct]")
            }
            Operation::Backspace => {
                write!(f, "[bksp]")
            }
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
enum Radix {
    Octal,
    Decimal,
}

impl From<Radix> for u64 {
    fn from(radix: Radix) -> Self {
        match radix {
            Radix::Octal => 8,
            Radix::Decimal => 10,
        }
    }
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
struct Number(u64);

impl Number {
    fn apply(self, operation: Operation) -> anyhow::Result<Number> {
        match operation {
            Operation::Append(digit) => {
                // TODO(optimization) - compute n * 10 + digit with checked_mul/checked_add instead of allocating digits
                let mut digits = self.as_digits(Radix::Decimal);
                digits.push(digit);
                Self::from_digits(&digits)
            }
            Operation::Multiply(digit) => Ok(Number(self.0 * u64::from(digit))),
            Operation::Divide(digit) => Ok(Number(self.0 / u64::from(digit))),
            Operation::Replace(from, to) => {
                // TODO(optimization) - walk the digits with n % 10 and n / 10, rebuilding by place value, instead of allocating digits
                let digits = self
                    .as_digits(Radix::Decimal)
                    .into_iter()
                    .map(|digit| if digit == from { to } else { digit })
                    .collect_vec();
                Self::from_digits(&digits)
            }
            // TODO(optimization) - walk the octal digits with n % 8 and n / 8, rebuilding in decimal place values, instead of allocating digits
            Operation::Octal => Self::from_digits(&self.as_digits(Radix::Octal)),
            Operation::Backspace => Ok(Number(self.0 / 10)),
        }
    }

    /// Builds a number from decimal digits, most significant first.
    fn from_digits(digits: &[u8]) -> anyhow::Result<Number> {
        if digits.is_empty() {
            return Err(anyhow!("Cannot build a number from no digits"));
        }
        digits
            .iter()
            .try_fold(0u64, |n, &digit| {
                if digit > 9 {
                    return Err(anyhow!("{digit} is not a decimal digit"));
                }
                n.checked_mul(10)
                    .and_then(|n| n.checked_add(u64::from(digit)))
                    .ok_or_else(|| anyhow!("{digits:?} overflows a u64"))
            })
            .map(Number)
    }

    /// Returns the digits of the number in the given base, most significant first.
    fn as_digits(self, radix: Radix) -> Vec<u8> {
        let radix = u64::from(radix);
        let mut digits: Vec<u8> =
            std::iter::successors(Some(self.0), |&n| (n >= radix).then_some(n / radix))
                .map(|n| u8::try_from(n % radix).expect("a digit is smaller than its radix"))
                .collect();
        digits.reverse();
        digits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse() -> anyhow::Result<()> {
        assert_eq!(
            parse("[3] [*2] [/4]\n[1->9]  [oct] [bksp]\n")?,
            vec![
                Operation::Append(3),
                Operation::Multiply(2),
                Operation::Divide(4),
                Operation::Replace(1, 9),
                Operation::Octal,
                Operation::Backspace,
            ]
        );
        Ok(())
    }

    #[test]
    fn test_parse_errors() {
        assert!(parse("").is_err(), "empty input has no operations");
        assert!(parse(" \n ").is_err(), "blank input has no operations");
        assert!(
            parse("[3] [mul] [4]").is_err(),
            "one bad token fails the parse"
        );
    }

    #[test]
    fn test_parse_operation() -> anyhow::Result<()> {
        assert_eq!(parse_operation("[0]")?, Operation::Append(0));
        assert_eq!(parse_operation("[9]")?, Operation::Append(9));
        assert_eq!(parse_operation("[*2]")?, Operation::Multiply(2));
        assert_eq!(parse_operation("[/4]")?, Operation::Divide(4));
        assert_eq!(parse_operation("[1->9]")?, Operation::Replace(1, 9));
        assert_eq!(parse_operation("[oct]")?, Operation::Octal);
        assert_eq!(parse_operation("[bksp]")?, Operation::Backspace);
        Ok(())
    }

    #[test]
    fn test_parse_operation_errors() {
        for token in [
            "[]", "3]", "[3", "3", "[10]", "[+5]", "[*12]", "[*]", "[/x]", "[1->]", "[->9]",
            "[12->3]", "[mul]", "[OCT]", "[²]", "[*²]",
        ] {
            assert!(parse_operation(token).is_err(), "{token} should not parse");
        }
    }

    #[test]
    fn test_as_digits() {
        assert_eq!(Number(0).as_digits(Radix::Decimal), vec![0]);
        assert_eq!(Number(7).as_digits(Radix::Decimal), vec![7]);
        assert_eq!(Number(10).as_digits(Radix::Decimal), vec![1, 0]);
        assert_eq!(Number(1203).as_digits(Radix::Decimal), vec![1, 2, 0, 3]);
        assert_eq!(
            Number(u64::MAX).as_digits(Radix::Decimal),
            vec![1, 8, 4, 4, 6, 7, 4, 4, 0, 7, 3, 7, 0, 9, 5, 5, 1, 6, 1, 5]
        );
    }

    #[test]
    fn test_from_digits() {
        let from_digits = |digits: &[u8]| Number::from_digits(digits).map(|n| n.0).ok();

        assert_eq!(from_digits(&[0]), Some(0));
        assert_eq!(from_digits(&[1, 2, 0, 3]), Some(1203));
        assert_eq!(from_digits(&[0, 4, 2]), Some(42));
        assert_eq!(
            from_digits(&[1, 8, 4, 4, 6, 7, 4, 4, 0, 7, 3, 7, 0, 9, 5, 5, 1, 6, 1, 5]),
            Some(u64::MAX)
        );
        assert_eq!(from_digits(&[]), None);
        assert_eq!(from_digits(&[1, 10]), None);
        assert_eq!(
            from_digits(&[1, 8, 4, 4, 6, 7, 4, 4, 0, 7, 3, 7, 0, 9, 5, 5, 1, 6, 1, 6]),
            None
        );
    }

    #[test]
    fn test_as_digits_octal() {
        assert_eq!(Number(0).as_digits(Radix::Octal), vec![0]);
        assert_eq!(Number(8).as_digits(Radix::Octal), vec![1, 0]);
        assert_eq!(Number(123).as_digits(Radix::Octal), vec![1, 7, 3]);
    }

    #[test]
    fn test_apply_octal() -> anyhow::Result<()> {
        let once = Number(123).apply(Operation::Octal)?;
        assert_eq!(once.0, 173);
        let twice = once.apply(Operation::Octal)?;
        assert_eq!(twice.0, 255);
        Ok(())
    }

    #[test]
    fn test_apply_append() -> anyhow::Result<()> {
        assert_eq!(Number(12).apply(Operation::Append(3))?.0, 123);
        assert_eq!(Number(0).apply(Operation::Append(5))?.0, 5);
        assert!(
            Number(u64::MAX).apply(Operation::Append(0)).is_err(),
            "appending to u64::MAX overflows"
        );
        Ok(())
    }

    #[test]
    fn test_apply_multiply() -> anyhow::Result<()> {
        assert_eq!(Number(12).apply(Operation::Multiply(3))?.0, 36);
        assert_eq!(Number(12).apply(Operation::Multiply(0))?.0, 0);
        Ok(())
    }

    #[test]
    fn test_apply_divide() -> anyhow::Result<()> {
        assert_eq!(Number(12).apply(Operation::Divide(3))?.0, 4);
        assert_eq!(Number(7).apply(Operation::Divide(2))?.0, 3);
        assert_eq!(Number(9).apply(Operation::Divide(2))?.0, 4);
        Ok(())
    }

    #[test]
    fn test_apply_replace() -> anyhow::Result<()> {
        assert_eq!(Number(1213).apply(Operation::Replace(1, 9))?.0, 9293);
        assert_eq!(Number(123).apply(Operation::Replace(5, 9))?.0, 123);
        assert_eq!(Number(10).apply(Operation::Replace(1, 0))?.0, 0);
        Ok(())
    }

    #[test]
    fn test_apply_backspace() -> anyhow::Result<()> {
        assert_eq!(Number(123).apply(Operation::Backspace)?.0, 12);
        assert_eq!(Number(10).apply(Operation::Backspace)?.0, 1);
        assert_eq!(Number(7).apply(Operation::Backspace)?.0, 0);
        assert_eq!(Number(0).apply(Operation::Backspace)?.0, 0);
        Ok(())
    }

    #[test]
    fn test_bfs() -> anyhow::Result<()> {
        let operations = parse("[9] [*9] [/2] [1->9] [oct] [bksp]")?;
        assert_eq!(bfs(&operations, EndCondition::InputLength)?, 4268);
        assert_eq!(bfs(&operations, EndCondition::OutputLength)?, 35_332_647);
        Ok(())
    }
}
