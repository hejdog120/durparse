use std::error::Error;
use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Empty,
    InvalidNumber(String),
    MissingUnit(String),
    MissingValue(String),
    UnknownUnit(String),
    UnknownTarget(String),
    Overflow,
}

impl fmt::Display for ParseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Empty => write!(formatter, "duration is empty"),
            ParseError::InvalidNumber(value) => write!(formatter, "invalid number: {value}"),
            ParseError::MissingUnit(value) => write!(formatter, "missing unit after {value}"),
            ParseError::MissingValue(unit) => write!(formatter, "missing value before {unit}"),
            ParseError::UnknownUnit(unit) => write!(formatter, "unknown unit: {unit}"),
            ParseError::UnknownTarget(target) => write!(formatter, "unknown target unit: {target}"),
            ParseError::Overflow => write!(formatter, "duration is too large"),
        }
    }
}

impl Error for ParseError {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unit {
    Second,
    Minute,
    Hour,
    Day,
}

impl Unit {
    fn seconds(self) -> u64 {
        match self {
            Unit::Second => 1,
            Unit::Minute => 60,
            Unit::Hour => 3_600,
            Unit::Day => 86_400,
        }
    }

    fn from_char(ch: char) -> Option<Self> {
        match ch {
            's' => Some(Unit::Second),
            'm' => Some(Unit::Minute),
            'h' => Some(Unit::Hour),
            'd' => Some(Unit::Day),
            _ => None,
        }
    }
}

pub fn parse_duration(input: &str) -> Result<u64, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(ParseError::Empty);
    }

    let mut total = 0u64;
    let mut number = String::new();
    let mut saw_component = false;

    for ch in trimmed.chars() {
        if ch.is_ascii_digit() {
            number.push(ch);
            continue;
        }

        if ch.is_whitespace() {
            if number.is_empty() {
                continue;
            }
            return Err(ParseError::MissingUnit(number));
        }

        let unit = Unit::from_char(ch)
            .ok_or_else(|| ParseError::UnknownUnit(ch.to_string()))?;

        if number.is_empty() {
            return Err(ParseError::MissingValue(ch.to_string()));
        }

        let value: u64 = number
            .parse()
            .map_err(|_| ParseError::InvalidNumber(number.clone()))?;
        let part = value
            .checked_mul(unit.seconds())
            .ok_or(ParseError::Overflow)?;
        total = total.checked_add(part).ok_or(ParseError::Overflow)?;
        number.clear();
        saw_component = true;
    }

    if !number.is_empty() {
        return Err(ParseError::MissingUnit(number));
    }

    if !saw_component {
        return Err(ParseError::Empty);
    }

    Ok(total)
}

pub fn convert(seconds: u64, target: &str) -> Result<String, ParseError> {
    let (divisor, label) = match target {
        "sec" | "s" => (1, "sec"),
        "min" | "m" => (60, "min"),
        "hour" | "h" => (3_600, "hour"),
        "day" | "d" => (86_400, "day"),
        other => return Err(ParseError::UnknownTarget(other.to_string())),
    };

    Ok(format!("{} {}", seconds / divisor, label))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_compound_duration() {
        assert_eq!(parse_duration("1h30m").unwrap(), 5_400);
    }

    #[test]
    fn sums_repeated_units() {
        assert_eq!(parse_duration("10m5m").unwrap(), 900);
    }

    #[test]
    fn rejects_missing_unit() {
        assert_eq!(
            parse_duration("30"),
            Err(ParseError::MissingUnit("30".into()))
        );
    }

    #[test]
    fn converts_to_minutes() {
        assert_eq!(convert(5_400, "min").unwrap(), "90 min");
    }
}
