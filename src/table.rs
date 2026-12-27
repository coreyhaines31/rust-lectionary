//! Lookups in the 1871 Table of Lessons, embedded from `data/bcp-1871-lessons.tsv`.

use serde::Serialize;

use crate::date::{BadDate, Date, days_in_month, parse_month};
use crate::reference::{Passage, format_reference, parse_reference};

/// The 1871 Table of Lessons, one line per calendar day from 01-01 to 12-31 (366 lines),
/// exactly as `data/bcp-1871-lessons.tsv`. See `data/NOTICE.md` for the source and the line
/// format.
const TABLE: &str = include_str!("../data/bcp-1871-lessons.tsv");

/// One appointed lesson, as a reference only.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Lesson {
    /// Readable reference, such as "Genesis 1:20-2:3" or "Ezra 1; Ezra 3".
    pub reference: String,
    /// True when this is a proper lesson for the day's holy day rather than the daily course.
    pub proper: bool,
    /// The reference split into passages.
    pub passages: Vec<Passage>,
}

/// The first and second lessons at one service.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Office {
    pub first: Lesson,
    pub second: Lesson,
}

/// The lessons the calendar appoints for one date.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Readings {
    /// The date as `YYYY-MM-DD`.
    pub date: String,
    /// The fixed holy day on this date, such as "Epiphany", when the table has one.
    pub holy_day: Option<String>,
    pub morning: Office,
    pub evening: Office,
}

/// The index of each month's first day in the 366-line table, which always has February 29.
const MONTH_START: [usize; 12] = [0, 31, 60, 91, 121, 152, 182, 213, 244, 274, 305, 335];

/// The table line for `month` and `day`.
fn line(month: u32, day: u32) -> &'static str {
    let index = MONTH_START[month as usize - 1] + day as usize - 1;
    TABLE.lines().nth(index).expect("the table has 366 lines")
}

/// Builds a lesson from one table cell; a leading `*` marks a proper lesson. The reference text
/// is rebuilt from the parsed passages, so the two always agree (a test checks every cell
/// parses, so the raw-text fallback is never taken).
fn lesson(cell: &str) -> Lesson {
    let (proper, raw) = match cell.strip_prefix('*') {
        Some(rest) => (true, rest),
        None => (false, cell),
    };
    let passages = parse_reference(raw).unwrap_or_default();
    let reference = if passages.is_empty() {
        raw.to_owned()
    } else {
        format_reference(&passages)
    };
    Lesson {
        reference,
        proper,
        passages,
    }
}

/// Builds the readings for `d` from its table line.
fn readings_from(d: Date, line: &str) -> Readings {
    let f: Vec<&str> = line.split('\t').collect();
    Readings {
        date: d.to_string(),
        holy_day: Some(f[1]).filter(|h| !h.is_empty()).map(str::to_owned),
        morning: Office {
            first: lesson(f[2]),
            second: lesson(f[3]),
        },
        evening: Office {
            first: lesson(f[4]),
            second: lesson(f[5]),
        },
    }
}

/// The lessons for `d`. February 29 has its own lessons in the table, so a leap day gets them;
/// [`Date::parse`] refuses February 29 in other years.
///
/// # Panics
///
/// When `d.month` is outside 1 to 12 or `d.day` is 0, which [`Date::parse`] never returns.
pub fn for_date(d: Date) -> Readings {
    readings_from(d, line(d.month, d.day))
}

/// The lessons for a `YYYY-MM-DD` date, such as `2026-12-25`.
pub fn lookup(text: &str) -> Result<Readings, BadDate> {
    Ok(for_date(Date::parse(text)?))
}

/// The lessons for every day of `month` in `year`, first day first (28 or 29 days in February).
pub fn for_month(year: u32, month: u32) -> Result<Vec<Readings>, BadDate> {
    if !(1..=9999).contains(&year) || !(1..=12).contains(&month) {
        return Err(BadDate {
            input: format!("{year}-{month}"),
            reason: "the year must be 1 to 9999 and the month 1 to 12".into(),
        });
    }
    Ok((1..=days_in_month(year, month))
        .map(|day| for_date(Date { year, month, day }))
        .collect())
}

/// The lessons for every day of a `YYYY-MM` month, such as `2026-12`.
pub fn lookup_month(text: &str) -> Result<Vec<Readings>, BadDate> {
    let (year, month) = parse_month(text)?;
    for_month(year, month)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Asserts one lesson's reference and whether it is proper.
    #[track_caller]
    fn check_lesson(l: &Lesson, reference: &str, proper: bool) {
        assert_eq!(l.reference, reference);
        assert_eq!(l.proper, proper, "{reference}");
        assert!(!l.passages.is_empty());
    }

    /// Asserts all four lessons of `r`; `p` says which are proper (morning 1, 2, evening 1, 2).
    #[track_caller]
    fn check_readings(r: &Readings, refs: [&str; 4], p: [bool; 4]) {
        check_lesson(&r.morning.first, refs[0], p[0]);
        check_lesson(&r.morning.second, refs[1], p[1]);
        check_lesson(&r.evening.first, refs[2], p[2]);
        check_lesson(&r.evening.second, refs[3], p[3]);
    }

    #[test]
    fn the_embedded_table_matches_the_data_file() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data/bcp-1871-lessons.tsv");
        let file = std::fs::read(path).unwrap();
        assert_eq!(TABLE.as_bytes(), file.as_slice());
    }

    #[test]
    fn the_table_has_one_well_formed_line_per_day_of_a_leap_year() {
        let lines: Vec<&str> = TABLE.lines().collect();
        assert_eq!(lines.len(), 366);
        assert!(TABLE.ends_with('\n'));
        let mut i = 0;
        let mut holy_days = 0;
        for month in 1..=12 {
            assert_eq!(MONTH_START[month as usize - 1], i);
            for day in 1..=days_in_month(2028, month) {
                let f: Vec<&str> = lines[i].split('\t').collect();
                assert_eq!(f.len(), 6, "{}", lines[i]);
                assert_eq!(f[0], format!("{month:02}-{day:02}"));
                if !f[1].is_empty() {
                    holy_days += 1;
                }
                for cell in &f[2..] {
                    // Only a holy day has proper lessons, and every cell round-trips.
                    let (proper, reference) = match cell.strip_prefix('*') {
                        Some(rest) => (true, rest),
                        None => (false, *cell),
                    };
                    assert!(!proper || !f[1].is_empty(), "{}", lines[i]);
                    let parsed = parse_reference(reference).unwrap();
                    assert_eq!(format_reference(&parsed), reference);
                }
                i += 1;
            }
        }
        assert_eq!(holy_days, 24);
    }

    #[test]
    fn january_1_has_the_circumcisions_proper_lessons() {
        let r = lookup("2026-01-01").unwrap();
        assert_eq!(r.date, "2026-01-01");
        assert_eq!(r.holy_day.as_deref(), Some("Circumcision"));
        check_readings(
            &r,
            [
                "Genesis 17:9-end",
                "Romans 2:17-end",
                "Deuteronomy 10:12-end",
                "Colossians 2:8-17",
            ],
            [true; 4],
        );
    }

    #[test]
    fn january_2_turns_the_tables_exclusive_to_v_20_into_1_1_19() {
        let r = lookup("2026-01-02").unwrap();
        assert_eq!(r.holy_day, None);
        check_readings(
            &r,
            [
                "Genesis 1:1-19",
                "Matthew 1:18-end",
                "Genesis 1:20-2:3",
                "Acts 1",
            ],
            [false; 4],
        );
        assert_eq!(r.morning.first.passages[0].end_verse, Some(19));
    }

    #[test]
    fn january_6_has_the_epiphanys_proper_lessons() {
        let r = lookup("2026-01-06").unwrap();
        assert_eq!(r.holy_day.as_deref(), Some("Epiphany"));
        check_readings(
            &r,
            [
                "Isaiah 60",
                "Luke 3:15-22",
                "Isaiah 49:13-23",
                "John 2:1-11",
            ],
            [true; 4],
        );
    }

    #[test]
    fn december_25_has_christmas_days_proper_lessons() {
        let r = lookup("2026-12-25").unwrap();
        assert_eq!(r.holy_day.as_deref(), Some("Nativity of Christ"));
        check_readings(
            &r,
            [
                "Isaiah 9:1-7",
                "Luke 2:1-14",
                "Isaiah 7:10-16",
                "Titus 3:4-8",
            ],
            [true; 4],
        );
    }

    #[test]
    fn february_29_has_its_own_lessons_in_a_leap_year() {
        let r = lookup("2028-02-29").unwrap();
        assert_eq!(r.holy_day, None);
        check_readings(
            &r,
            [
                "Leviticus 19:1-18",
                "Matthew 7",
                "Leviticus 19:30-20:8",
                "Romans 12",
            ],
            [false; 4],
        );
        assert!(lookup("2026-02-29").is_err());
    }

    #[test]
    fn a_holy_day_with_only_proper_first_lessons_keeps_the_daily_second_lessons() {
        let r = lookup("2026-02-24").unwrap();
        assert_eq!(r.holy_day.as_deref(), Some("St. Matthias"));
        check_readings(
            &r,
            [
                "1 Samuel 2:27-35",
                "Mark 1:21-end",
                "Isaiah 22:15-end",
                "Romans 8:1-17",
            ],
            [true, false, true, false],
        );
    }

    #[test]
    fn a_lesson_can_join_passages_that_are_not_contiguous() {
        let r = lookup("2026-06-17").unwrap();
        assert_eq!(r.evening.first.reference, "Ezra 1; Ezra 3");
        assert_eq!(r.evening.first.passages.len(), 2);
    }

    #[test]
    fn march_1_is_the_same_in_leap_and_common_years() {
        let common = lookup("2026-03-01").unwrap();
        let leap = lookup("2028-03-01").unwrap();
        assert_eq!(common.morning.first.reference, "Leviticus 25:1-17");
        assert_eq!(leap.morning.first.reference, "Leviticus 25:1-17");
        assert_eq!(common.evening.second.reference, "Romans 11:1-24");
        assert_eq!(leap.evening, common.evening);
    }

    #[test]
    fn december_31_is_the_last_line() {
        let r = lookup("2026-12-31").unwrap();
        check_readings(
            &r,
            [
                "Isaiah 65:8-end",
                "Revelation 21:15-22:5",
                "Isaiah 66",
                "Revelation 22:6-end",
            ],
            [false; 4],
        );
    }

    #[test]
    fn a_month_lists_each_day_in_order() {
        let feb = for_month(2026, 2).unwrap();
        assert_eq!(feb.len(), 28);
        assert_eq!(feb[0].date, "2026-02-01");
        assert_eq!(feb[27].date, "2026-02-28");
        assert_eq!(feb[27].morning.first.reference, "Leviticus 14:1-22");
        let leap = lookup_month("2028-02").unwrap();
        assert_eq!(leap.len(), 29);
        assert_eq!(leap[28].morning.second.reference, "Matthew 7");
        let dec = lookup_month("2026-12").unwrap();
        assert_eq!(dec.len(), 31);
        assert_eq!(dec[24].holy_day.as_deref(), Some("Nativity of Christ"));
        assert!(lookup_month("2026-13").is_err());
        assert!(for_month(2026, 0).is_err());
        assert!(for_month(10000, 1).is_err());
        assert!(for_month(0, 1).is_err());
    }
}
