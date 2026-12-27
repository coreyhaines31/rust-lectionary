//! The Morning and Evening Prayer lessons that the 1871 revision of the 1662 Book of Common
//! Prayer Table of Lessons appoints for a date, as references only.

mod date;
mod reference;
mod table;

pub use date::{BadDate, Date, days_in_month, is_leap_year, month_name, parse_month};
pub use reference::{BadReference, Passage, format_reference, parse_passage, parse_reference};
pub use table::{Lesson, Office, Readings, for_date, for_month, lookup, lookup_month};
