#![deny(missing_docs)]

//! Moment.js-style date handling over the proleptic Gregorian calendar:
//! construction from unix milliseconds, add/subtract of days, months and
//! years, diff, token formatting, unix conversions and start/end of
//! units. Zero dependencies.
//!
//! ```rust
//! use moment_guru::{days_from_civil, Moment};
//!
//! let moment = Moment::from_unix_ms(0).utc();
//! assert_eq!(moment.format("YYYY-MM-DD"), "1970-01-01");
//! ```

use std::fmt;

/// A UTC moment backed by unix milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Moment {
    unix_ms: i64,
}

/// days from 1970-01-01 (Howard Hinnant's algorithm).
pub fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = if year >= 0 { year } else { year - 399 } / 400;
    let year_of_era = year - era * 400;
    let month_shift = (month + 9) % 12;
    let day_of_year = (153 * month_shift + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}

/// (year, month, day) from days since 1970-01-01.
pub fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let day_of_era = z - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_shift = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * month_shift + 2) / 5 + 1;
    let month = month_shift + if month_shift < 10 { 3 } else { -9 };
    (year + if month <= 2 { 1 } else { 0 }, month, day)
}

/// Whether `year` is a Gregorian leap year.
pub fn is_leap(year: i64) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Number of days in `month` (1-12) of `year`.
pub fn days_in_month(year: i64, month: i64) -> i64 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap(year) => 29,
        2 => 28,
        _ => 30,
    }
}

impl Moment {
    /// From unix milliseconds.
    pub fn from_unix_ms(unix_ms: i64) -> Self {
        Self { unix_ms }
    }

    /// From a civil UTC date/time; out-of-range days clamp to month end.
    pub fn from_utc(year: i64, month: i64, day: i64, hour: i64, minute: i64, second: i64) -> Self {
        let (year, month) = if month < 1 {
            (year - 1, 12 + month % 12)
        } else if month > 12 {
            (year + (month - 1) / 12, (month - 1) % 12 + 1)
        } else {
            (year, month)
        };
        let clamped_day = day.min(days_in_month(year, month)).max(1);
        let days = days_from_civil(year, month, clamped_day);
        Self {
            unix_ms: (days * 86_400_000) + hour * 3_600_000 + minute * 60_000 + second * 1000,
        }
    }

    /// The unix milliseconds.
    pub fn unix_ms(&self) -> i64 {
        self.unix_ms
    }

    /// The unix seconds.
    pub fn unix(&self) -> i64 {
        self.unix_ms / 1000
    }

    /// Self (a UTC moment is already UTC — kept for Moment.js parity).
    pub fn utc(&self) -> Self {
        *self
    }

    fn parts(&self) -> (i64, i64, i64, i64, i64, i64) {
        let days = self.unix_ms.div_euclid(86_400_000);
        let ms_of_day = self.unix_ms.rem_euclid(86_400_000);
        let (year, month, day) = civil_from_days(days);
        (
            year,
            month,
            day,
            ms_of_day / 3_600_000,
            ms_of_day % 3_600_000 / 60_000,
            ms_of_day % 60_000 / 1000,
        )
    }

    /// Adds days (fractional calendar-independent, DST-free UTC math).
    pub fn add_days(&self, days: i64) -> Self {
        Self {
            unix_ms: self.unix_ms + days * 86_400_000,
        }
    }

    /// Subtracts days.
    pub fn subtract_days(&self, days: i64) -> Self {
        self.add_days(-days)
    }

    /// Adds months clamping the day to the target month's length.
    pub fn add_months(&self, months: i64) -> Self {
        let (year, month, day, hour, minute, second) = self.parts();
        let total = month - 1 + months;
        let new_year = year + total.div_euclid(12);
        let new_month = total.rem_euclid(12) + 1;
        let new_day = day.min(days_in_month(new_year, new_month));
        Self::from_utc(new_year, new_month, new_day, hour, minute, second)
    }

    /// Adds years clamping February 29 to February 28.
    pub fn add_years(&self, years: i64) -> Self {
        let (year, month, day, hour, minute, second) = self.parts();
        let new_year = year + years;
        let new_day = day.min(days_in_month(new_year, month));
        Self::from_utc(new_year, month, new_day, hour, minute, second)
    }

    /// Whole-day difference: `other - self` in days.
    pub fn diff_days(&self, other: &Self) -> i64 {
        (other.unix_ms - self.unix_ms).div_euclid(86_400_000)
    }

    /// Whole-hour difference.
    pub fn diff_hours(&self, other: &Self) -> i64 {
        (other.unix_ms - self.unix_ms).div_euclid(3_600_000)
    }

    /// Start of the day (00:00:00.000 UTC).
    pub fn start_of_day(&self) -> Self {
        Self {
            unix_ms: self.unix_ms.div_euclid(86_400_000) * 86_400_000,
        }
    }

    /// Start of the month.
    pub fn start_of_month(&self) -> Self {
        let (year, month, ..) = self.parts();
        Self::from_utc(year, month, 1, 0, 0, 0)
    }

    /// Start of the year.
    pub fn start_of_year(&self) -> Self {
        let (year, ..) = self.parts();
        Self::from_utc(year, 1, 1, 0, 0, 0)
    }

    /// Token formatting: YYYY, MM, DD, HH, mm, ss.
    pub fn format(&self, pattern: &str) -> String {
        let (year, month, day, hour, minute, second) = self.parts();
        pattern
            .replace("YYYY", &format!("{year:04}"))
            .replace("MM", &format!("{month:02}"))
            .replace("DD", &format!("{day:02}"))
            .replace("HH", &format!("{hour:02}"))
            .replace("mm", &format!("{minute:02}"))
            .replace("ss", &format!("{second:02}"))
    }
}

impl fmt::Display for Moment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.format("YYYY-MM-DD HH:mm:ss"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn epoch_and_format_tokens() {
        let moment = Moment::from_unix_ms(0).utc();
        assert_eq!(moment.format("YYYY-MM-DD HH:mm:ss"), "1970-01-01 00:00:00");
        let later = Moment::from_unix_ms(1_700_000_000_000);
        assert_eq!(later.format("YYYY-MM-DD"), "2023-11-14");
    }

    #[test]
    fn civil_round_trip_and_leap_years() {
        assert!(is_leap(2024));
        assert!(!is_leap(1900));
        assert_eq!(days_in_month(2024, 2), 29);
        assert_eq!(days_in_month(2023, 2), 28);
        let leap = Moment::from_utc(2024, 2, 29, 12, 0, 0);
        let (year, month, day, ..) = leap.parts();
        assert_eq!((year, month, day), (2024, 2, 29));
    }

    #[test]
    fn month_add_clamps_day() {
        let jan31 = Moment::from_utc(2023, 1, 31, 0, 0, 0);
        let feb = jan31.add_months(1);
        let (year, month, day, ..) = feb.parts();
        assert_eq!((year, month, day), (2023, 2, 28));
    }

    #[test]
    fn year_add_clamps_leap_day() {
        let leap = Moment::from_utc(2024, 2, 29, 0, 0, 0);
        let next = leap.add_years(1);
        let (year, month, day, ..) = next.parts();
        assert_eq!((year, month, day), (2025, 2, 28));
    }

    #[test]
    fn days_math_and_diff() {
        let base = Moment::from_utc(2023, 5, 10, 0, 0, 0);
        let plus = base.add_days(5);
        let (year, month, day, ..) = plus.parts();
        assert_eq!((year, month, day), (2023, 5, 15));
        assert_eq!(base.diff_days(&plus), 5);
        assert_eq!(plus.subtract_days(5), base);
    }

    #[test]
    fn start_of_units_and_ordering() {
        let moment = Moment::from_utc(2023, 5, 10, 15, 42, 7);
        assert_eq!(moment.start_of_day().format("HH:mm:ss"), "00:00:00");
        assert_eq!(moment.start_of_month().format("MM-DD"), "05-01");
        assert_eq!(moment.start_of_year().format("YYYY"), "2023");
        assert!(moment.start_of_day() < moment);
    }
}
