use super::{Delay, Error};

type Outcome = Result<(), Box<dyn std::error::Error>>;

#[test]
fn parses_exact_delays() -> Outcome {
    for (text, seconds) in [
        ("0m", 0),
        ("31m", 1_860),
        ("8h", 28_800),
        ("8h45m", 31_500),
        ("90m", 5_400),
        ("1h90m", 9_000),
        ("23h59m", 86_340),
    ] {
        assert_eq!(text.parse::<Delay>()?.seconds(), seconds);
    }
    Ok(())
}

#[test]
fn rejects_ambiguous_and_overflowing_delays() {
    for text in [
        "", "1", "1d", "-1m", "2.5h", "5m5m", "5m1h", "8h 45m",
        "8h45mx", "９m",
    ] {
        assert_eq!(text.parse(), Err::<Delay, _>(Error::Syntax));
    }
    assert_eq!("4294967296m".parse(), Err::<Delay, _>(Error::Range));
    assert_eq!("71582788h16m".parse(), Err::<Delay, _>(Error::Range));
}

#[test]
fn rejects_a_full_day_or_more() {
    for text in ["24h", "1440m", "23h60m", "25h"] {
        assert_eq!(text.parse(), Err::<Delay, _>(Error::Range));
    }
    assert_eq!(Delay::from_seconds(86_400).seconds(), 86_399);
}
