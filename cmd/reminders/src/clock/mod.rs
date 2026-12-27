use crate::delay::Delay;
use error::{FormatSnafu, NowSnafu, TimestampSnafu};
use snafu::ResultExt;
use time::{
    Duration, OffsetDateTime, UtcOffset,
    format_description::BorrowedFormatItem,
    macros::format_description,
};

pub use error::Error;

mod error;

pub const SECOND: i64 = 1_000;
const NANOS_PER_MILLI: i128 = 1_000_000;
const STAMP: &[BorrowedFormatItem<'_>] = format_description!(
    "[year]-[month]-[day] [hour]:[minute]:[second] \
     [offset_hour sign:mandatory]:[offset_minute]"
);
const TIME_OF_DAY: &[BorrowedFormatItem<'_>] =
    format_description!("[hour]:[minute]:[second]");
const HOUR_MINUTE: &[BorrowedFormatItem<'_>] =
    format_description!("[hour]:[minute]");

pub fn now() -> Result<i64, Error> {
    i64::try_from(
        OffsetDateTime::now_utc()
            .unix_timestamp_nanos()
            .div_euclid(NANOS_PER_MILLI),
    )
    .context(NowSnafu)
}

pub fn deadline(now: i64, delay: Delay) -> i64 {
    now.saturating_add(
        i64::from(delay.seconds()).saturating_mul(SECOND),
    )
}

pub fn stamp(timestamp: i64) -> Result<String, Error> {
    _format(timestamp, STAMP)
}

pub fn local_date(timestamp: i64) -> Option<time::Date> {
    _local(timestamp).ok().map(OffsetDateTime::date)
}

pub fn countdown(milliseconds: i64) -> String {
    let remaining = Duration::milliseconds(milliseconds).abs();
    if remaining < Duration::minutes(1) {
        return format!(
            "{}s",
            remaining
                .whole_milliseconds()
                .saturating_add(999)
                .div_euclid(1_000)
        );
    }
    let hours = remaining.whole_hours();
    let minutes = remaining.whole_minutes() % 60;
    match (hours, minutes) {
        (0, _) => format!("{minutes}m"),
        (_, 0) => format!("{hours}h"),
        _ => format!("{hours}h{minutes}m"),
    }
}

pub fn time_of_day(timestamp: i64) -> Result<String, Error> {
    _format(timestamp, TIME_OF_DAY)
}

pub fn hour_minute(timestamp: i64) -> Result<String, Error> {
    _format(timestamp, HOUR_MINUTE)
}

fn _format(
    timestamp: i64,
    format: &[BorrowedFormatItem<'_>],
) -> Result<String, Error> {
    _local(timestamp)?
        .format(format)
        .context(FormatSnafu { timestamp })
}

// an unknown local offset falls back to UTC rather than failing
fn _local(timestamp: i64) -> Result<OffsetDateTime, Error> {
    let utc = OffsetDateTime::from_unix_timestamp_nanos(
        i128::from(timestamp).saturating_mul(NANOS_PER_MILLI),
    )
    .context(TimestampSnafu { timestamp })?;
    let offset =
        UtcOffset::local_offset_at(utc).unwrap_or(UtcOffset::UTC);
    Ok(utc.to_offset(offset))
}
