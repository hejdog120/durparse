use durparse::{convert, parse_duration, ParseError};

#[test]
fn parses_single_units() {
    assert_eq!(parse_duration("45s").unwrap(), 45);
    assert_eq!(parse_duration("10m").unwrap(), 600);
    assert_eq!(parse_duration("2h").unwrap(), 7_200);
    assert_eq!(parse_duration("1d").unwrap(), 86_400);
}

#[test]
fn parses_compound_with_spaces() {
    assert_eq!(parse_duration("1h 30m").unwrap(), 5_400);
    assert_eq!(parse_duration("2d4h15m").unwrap(), 188_100);
}

#[test]
fn parses_zero() {
    assert_eq!(parse_duration("0s").unwrap(), 0);
}

#[test]
fn rejects_empty_input() {
    assert_eq!(parse_duration("   "), Err(ParseError::Empty));
}

#[test]
fn rejects_unknown_unit() {
    assert_eq!(
        parse_duration("10x"),
        Err(ParseError::UnknownUnit("x".into()))
    );
}

#[test]
fn rejects_missing_value() {
    assert_eq!(
        parse_duration("h"),
        Err(ParseError::MissingValue("h".into()))
    );
}

#[test]
fn rejects_space_between_number_and_unit() {
    assert_eq!(
        parse_duration("30 m"),
        Err(ParseError::MissingUnit("30".into()))
    );
}

#[test]
fn rejects_overflow() {
    assert_eq!(
        parse_duration("18446744073709551615s1s"),
        Err(ParseError::Overflow)
    );
}

#[test]
fn converts_to_hours_and_days() {
    assert_eq!(convert(5_400, "hour").unwrap(), "1 hour");
    assert_eq!(convert(187_500, "day").unwrap(), "2 day");
}

#[test]
fn rejects_unknown_target() {
    assert_eq!(
        convert(60, "week"),
        Err(ParseError::UnknownTarget("week".into()))
    );
}
