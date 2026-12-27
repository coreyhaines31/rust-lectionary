//! Gregorian `YYYY-MM-DD` dates and `YYYY-MM` months.

use std::fmt;
use std::str::FromStr;

/// A calendar date in the Gregorian calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    pub year: u32,
    pub month: u32,
    pub day: u32,
}

/// Text that is not a valid `YYYY-MM-DD` date (or `YYYY-MM` month); `reason` says why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadDate {
    /// The text as given, before trimming.
    pub input: String,
    pub reason: String,
}

impl BadDate {
    fn new(input: &str, reason: impl Into<String>) -> Self {
        BadDate {
            input: input.to_owned(),
            reason: reason.into(),
        }
    }
}

impl fmt::Display for BadDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid date \"{}\": {}", self.input, self.reason)
    }
}

impl std::error::Error for BadDate {}

/// True when `year` has a February 29 (Gregorian rule).
pub fn is_leap_year(year: u32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// The number of days in `month` (1 to 12) of `year`; 0 for a month outside 1 to 12.
pub fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if is_leap_year(year) => 29,
        2 => 28,
        _ => 0,
    }
}

/// The English name of `month` (1 to 12); empty for any other number.
pub fn month_name(month: u32) -> &'static str {
    const NAMES: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    match month {
        1..=12 => NAMES[month as usize - 1],
        _ => "",
    }
}

/// Reads the ASCII digits `s[range]` as a number, or fails with `reason`.
fn digits(
    s: &[u8],
    range: std::ops::Range<usize>,
    input: &str,
    reason: &str,
) -> Result<u32, BadDate> {
    s[range].iter().try_fold(0, |n, &c| {
        if c.is_ascii_digit() {
            Ok(n * 10 + u32::from(c - b'0'))
        } else {
            Err(BadDate::new(input, reason))
        }
    })
}

/// Checks the year and month ranges that dates and months share.
fn check_year_month(input: &str, year: u32, month: u32) -> Result<(), BadDate> {
    if year == 0 {
        return Err(BadDate::new(input, "the year must be from 0001 to 9999"));
    }
    if !(1..=12).contains(&month) {
        return Err(BadDate::new(input, "the month must be from 01 to 12"));
    }
    Ok(())
}

/// Reads the year and month of a trimmed `YYYY-MM...` string.
fn year_month(s: &[u8], input: &str) -> Result<(u32, u32), BadDate> {
    let year = digits(s, 0..4, input, "the year must be four digits")?;
    let month = digits(s, 5..7, input, "the month must be two digits")?;
    Ok((year, month))
}

impl Date {
    /// Parses `YYYY-MM-DD`, such as `2026-12-25`, ignoring surrounding whitespace.
    /// February 29 is accepted only in a leap year.
    pub fn parse(text: &str) -> Result<Date, BadDate> {
        let s = text.trim().as_bytes();
        if s.len() != 10 || s[4] != b'-' || s[7] != b'-' {
            return Err(BadDate::new(
                text,
                "expected YYYY-MM-DD, such as 2026-12-25",
            ));
        }
        let (year, month) = year_month(s, text)?;
        let day = digits(s, 8..10, text, "the day must be two digits")?;
        check_year_month(text, year, month)?;
        let last = days_in_month(year, month);
        if day == 0 || day > last {
            if month == 2 && day == 29 {
                return Err(BadDate::new(
                    text,
                    format!("{year} is not a leap year, so February has 28 days"),
                ));
            }
            return Err(BadDate::new(
                text,
                format!(
                    "day {day} is outside {}, which has {last} days",
                    month_name(month)
                ),
            ));
        }
        Ok(Date { year, month, day })
    }
}

impl FromStr for Date {
    type Err = BadDate;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Date::parse(s)
    }
}

/// `YYYY-MM-DD`, zero-padded.
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// Parses `YYYY-MM`, such as `2026-12`, into its year and month, ignoring surrounding
/// whitespace.
pub fn parse_month(text: &str) -> Result<(u32, u32), BadDate> {
    let s = text.trim().as_bytes();
    if s.len() != 7 || s[4] != b'-' {
        return Err(BadDate::new(text, "expected YYYY-MM, such as 2026-12"));
    }
    let (year, month) = year_month(s, text)?;
    check_year_month(text, year, month)?;
    Ok((year, month))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Asserts that `text` is refused and that the reason mentions `part`.
    #[track_caller]
    fn expect_bad_date(text: &str, part: &str) {
        let e = Date::parse(text).expect_err(text);
        assert_eq!(e.input, text);
        assert!(e.reason.contains(part), "{text}: {}", e.reason);
    }

    #[test]
    fn parses_a_plain_date() {
        let d = Date::parse("2026-12-25").unwrap();
        assert_eq!(
            d,
            Date {
                year: 2026,
                month: 12,
                day: 25
            }
        );
        assert_eq!(d.to_string(), "2026-12-25");
        assert_eq!("2026-12-25".parse::<Date>().unwrap(), d);
    }

    #[test]
    fn trims_surrounding_spaces_and_pads_when_formatting() {
        let d = Date::parse(" 0033-04-03 ").unwrap();
        assert_eq!(
            d,
            Date {
                year: 33,
                month: 4,
                day: 3
            }
        );
        assert_eq!(d.to_string(), "0033-04-03");
    }

    #[test]
    fn february_29_follows_the_gregorian_leap_year_rule() {
        assert_eq!(Date::parse("2028-02-29").unwrap().day, 29);
        assert_eq!(Date::parse("2000-02-29").unwrap().day, 29);
        expect_bad_date("2026-02-29", "not a leap year");
        expect_bad_date("1900-02-29", "not a leap year");
        expect_bad_date("2028-02-30", "February");
        assert_eq!(
            Date::parse("2026-02-29").unwrap_err().to_string(),
            "invalid date \"2026-02-29\": 2026 is not a leap year, so February has 28 days"
        );
    }

    #[test]
    fn refuses_days_past_the_end_of_the_month() {
        expect_bad_date("2026-04-31", "April, which has 30 days");
        expect_bad_date("2026-01-32", "January, which has 31 days");
        expect_bad_date("2026-01-00", "January");
        assert_eq!(
            Date::parse("2026-01-00").unwrap_err().reason,
            "day 0 is outside January, which has 31 days"
        );
    }

    #[test]
    fn refuses_malformed_text() {
        expect_bad_date("", "expected YYYY-MM-DD");
        expect_bad_date("2026-1-5", "expected YYYY-MM-DD");
        expect_bad_date("2026/12/25", "expected YYYY-MM-DD");
        expect_bad_date("2026-12-25T00", "expected YYYY-MM-DD");
        expect_bad_date("20x6-12-25", "year must be four digits");
        expect_bad_date("2026-1a-25", "month must be two digits");
        expect_bad_date("2026-12-2x", "day must be two digits");
        expect_bad_date("2026-13-01", "month must be from 01 to 12");
        expect_bad_date("2026-00-10", "month must be from 01 to 12");
        expect_bad_date("0000-01-01", "year must be from 0001");
        // Ten bytes but not ten ASCII characters.
        expect_bad_date("2026-é-25", "month must be two digits");
    }

    #[test]
    fn parses_months() {
        assert_eq!(parse_month("2026-12").unwrap(), (2026, 12));
        assert_eq!(parse_month(" 2026-12 ").unwrap(), (2026, 12));
        assert!(parse_month("2026-13").is_err());
        assert!(parse_month("2026-12-01").is_err());
        assert!(parse_month("26-12").is_err());
        assert_eq!(parse_month("0000-01").unwrap_err().input, "0000-01");
    }

    #[test]
    fn counts_days_in_each_month() {
        assert_eq!(days_in_month(2026, 2), 28);
        assert_eq!(days_in_month(2028, 2), 29);
        assert_eq!(days_in_month(2100, 2), 28);
        assert_eq!(days_in_month(2000, 2), 29);
        assert_eq!(days_in_month(2026, 9), 30);
        assert_eq!(days_in_month(2026, 12), 31);
        assert_eq!(days_in_month(2026, 13), 0);
        assert_eq!(month_name(4), "April");
        assert_eq!(month_name(0), "");
    }
}
