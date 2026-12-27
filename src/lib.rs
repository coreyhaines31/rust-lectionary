//! The Morning and Evening Prayer lessons that the 1871 revision of the 1662 Book of Common
//! Prayer Table of Lessons appoints for a date, as references only. This is not the Revised
//! Common Lectionary, and the crate contains no Bible text.
//!
//! ```
//! # fn main() -> Result<(), lectionary::BadDate> {
//! let r = lectionary::lookup("2026-12-25")?;
//! assert_eq!(r.holy_day.as_deref(), Some("Nativity of Christ"));
//! assert_eq!(r.morning.second.reference, "Luke 2:1-14");
//! assert!(r.morning.second.proper);
//!
//! let december = lectionary::lookup_month("2026-12")?;
//! assert_eq!(december.len(), 31);
//! # Ok(())
//! # }
//! ```
//!
//! The table covers fixed dates only: the daily course and the proper lessons of fixed holy
//! days. Sundays and moveable holy days, which depend on the date of Easter, are not computed.

mod date;
mod reference;
mod table;

pub use date::{BadDate, Date, days_in_month, is_leap_year, month_name, parse_month};
pub use reference::{BadReference, Passage, format_reference, parse_passage, parse_reference};
pub use table::{Lesson, Office, Readings, for_date, for_month, lookup, lookup_month};
