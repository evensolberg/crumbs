//! The current local time.
//!
//! jiff's `ZonedDateTime::now()` treats a `TZ` value it cannot resolve as
//! UTC, silently. chrono, which crumbs used before, ignored such a `TZ` and
//! used the system zone, so dates and `[start]`/`[stop]` timestamps stayed
//! in local time. Everything that needs "now" or "today" goes through here
//! to keep that.

use jiff::{Timestamp, ZonedDateTime, civil::Date, tz::TimeZone};

/// `TZ` if it resolves, else the system zone, else UTC.
fn local_tz() -> TimeZone {
    TimeZone::try_system()
        .or_else(|_| TimeZone::try_system_with_tz_env(None))
        .unwrap_or(TimeZone::UTC)
}

/// The current time in the local time zone.
#[must_use]
pub fn now() -> ZonedDateTime {
    Timestamp::now().to_zoned_datetime(local_tz())
}

/// Today's date in the local time zone.
#[must_use]
pub fn today() -> Date {
    now().date()
}
