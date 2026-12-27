# rust-lectionary

A Rust library and CLI that return the Bible lessons appointed for Morning and Evening Prayer on
a given date by the **1871 revision of the 1662 Book of Common Prayer Table of Lessons**. It is
the Rust version of [blood-lectionary](https://github.com/coreyhaines31/blood-lectionary); there
is also a Go version, [go-lectionary](https://github.com/coreyhaines31/go-lectionary).

It works with references, dictionary entries or dates only, and **contains no Bible text**. It
returns references such as `Isaiah 9:1-7`, never the verses themselves.

```text
$ lectionary 2026-12-25
2026-12-25  Nativity of Christ
Morning Prayer
  First Lesson:   *Isaiah 9:1-7
  Second Lesson:  *Luke 2:1-14
Evening Prayer
  First Lesson:   *Isaiah 7:10-16
  Second Lesson:  *Titus 3:4-8
* proper lesson for the holy day
```

The lessons come from the Table of Lessons in the Calendar of the 1662 Book of Common Prayer, as
revised in 1871: the table printed in English prayer books from 1872. This is **not the Revised
Common Lectionary**, and it contains nothing from any copyrighted modern lectionary. The library
does not fetch, search or display Bible text, call any Bible API, or bundle any translation. It
makes no network calls and keeps no accounts, analytics or telemetry.

## Build

You need Rust 1.85 or newer. From this directory:

```sh
cargo build --release              # builds target/release/lectionary
cargo test
sh tools/smoke.sh                  # optional CLI smoke test of target/release/lectionary
```

To install the CLI on your `PATH`, run `cargo install --path .`.

## Run the CLI

```text
lectionary [--json] YYYY-MM-DD
lectionary [--json] --month YYYY-MM
lectionary --help | --version
```

A lesson marked `*` is a proper lesson for the day's holy day. `--month` prints every day of a
month:

```text
$ lectionary --month 2026-12
2026-12-01
  Morning: Isaiah 21:1-12 | 1 Peter 3:8-4:6
  Evening: Isaiah 22:1-14 | John 11:47-12:19
2026-12-02
  Morning: Isaiah 22:15-end | 1 Peter 4:7-end
  Evening: Isaiah 23 | John 12:20-end
...
```

`--json` prints the same data as JSON on one line:

```text
$ lectionary --json 2026-01-06
{"date":"2026-01-06","holy_day":"Epiphany","morning":{"first":{"reference":"Isaiah 60","proper":true,"passages":[{"book":"Isaiah","start_chapter":60,"start_verse":1,"end_chapter":60,"end_verse":null}]},"second":{"reference":"Luke 3:15-22",...}},"evening":{...}}
```

Each lesson has a readable `reference`, a `proper` flag, and `passages` with numeric chapters and
verses. `end_verse` is `null` when the lesson runs to the end of the chapter, and `holy_day` is
`null` on ordinary days. With `--month`, the output is `{"month":"2026-12","days":[...]}`.

The CLI exits 0 on success and 2 on bad input, such as `2026-13-01`, `2026-02-29`, a malformed
date, a missing date, an unknown flag, or both a date and `--month`. The message goes to
standard error. It exits 1 if it cannot write to standard output.

## Use the library

There is no crates.io release yet, so depend on a commit of this repository:

```toml
[dependencies]
lectionary = { git = "https://github.com/coreyhaines31/rust-lectionary", rev = "<commit SHA>" }
```

```rust
fn main() -> Result<(), lectionary::BadDate> {
    let r = lectionary::lookup("2026-12-25")?;
    assert_eq!(r.holy_day.as_deref(), Some("Nativity of Christ"));
    assert_eq!(r.morning.second.reference, "Luke 2:1-14");
    assert!(r.morning.second.proper);

    let december = lectionary::lookup_month("2026-12")?;
    assert_eq!(december.len(), 31);
    Ok(())
}
```

The public API, all at the crate root:

| Item | What it does |
| --- | --- |
| `lookup(text: &str) -> Result<Readings, BadDate>` | Lessons for a `YYYY-MM-DD` date |
| `for_date(d: Date) -> Readings` | Lessons for a parsed date |
| `lookup_month(text: &str) -> Result<Vec<Readings>, BadDate>` | Every day of a `YYYY-MM` month |
| `for_month(year: u32, month: u32) -> Result<Vec<Readings>, BadDate>` | Every day of a month |
| `Date::parse(text)` (also `str::parse::<Date>()`), `Date`'s `Display` | `YYYY-MM-DD` dates |
| `parse_month(text: &str) -> Result<(u32, u32), BadDate>` | `YYYY-MM` months |
| `is_leap_year(year)`, `days_in_month(year, month)`, `month_name(month)` | Calendar helpers |
| `Readings { date, holy_day: Option<String>, morning: Office, evening: Office }` | One day's lessons |
| `Office { first: Lesson, second: Lesson }` | One service |
| `Lesson { reference: String, proper: bool, passages: Vec<Passage> }` | One lesson |
| `Passage { book, start_chapter, start_verse, end_chapter, end_verse: Option<u32> }` | A run of verses |
| `parse_reference(text)`, `parse_passage(text)`, `format_reference(&passages)`, `Passage`'s `Display` | Reference text |
| `BadDate { input, reason }`, `BadReference { input, reason }` | Errors, with `Display` and `std::error::Error` |

`Readings`, `Office`, `Lesson` and `Passage` implement `serde::Serialize`, so
`serde_json::to_string(&r)` gives the CLI's JSON.

## Dependencies

The library and the CLI depend on [serde](https://crates.io/crates/serde) (with `derive`) for
the `Serialize` implementations and [serde_json](https://crates.io/crates/serde_json) for the
CLI's JSON. Everything else, including the command-line parser, uses only the standard library.
`Cargo.lock` is committed.

## February 29

The 1871 table gives February 29 its own lessons: Leviticus 19:1-18, Matthew 7, Leviticus
19:30-20:8 and Romans 12, read only in a leap year. `lectionary 2028-02-29` returns them, and
`lectionary 2026-02-29` exits 2, because 2026 has no February 29. Leap years follow the
Gregorian rule (2000 is one, 1900 is not). March 1 and every later date get the same lessons in
leap and common years, and St. Matthias stays on February 24.

## How references are written

The printed table writes "Genesis 1 to v. 20" for a lesson that stops before verse 20, because
the next lesson starts at verse 20. This library gives the last verse read, `Genesis 1:1-19`.
A lesson that runs to the end of a chapter is written `Genesis 17:9-end`, because the table
gives no closing verse and the library carries no verse counts. Numbering follows the King James
Version, which the table was made for, including in the Apocrypha (Wisdom, Ecclesiasticus,
Baruch). To convert references to another numbering system, see rust-versification below.

## Limits of v1

- **Fixed dates only.** The library returns what the calendar appoints for a date. On Sundays
  and on moveable holy days (Ash Wednesday, Holy Week, Easter Week, Ascension Day, Whitsun Week)
  the prayer book appoints proper lessons that depend on the date of Easter and take the place
  of the calendar's; v1 does not compute those, and it does not apply the rules for a holy day
  that falls on a Sunday.
- **One table.** It does not include the original 1662 Kalendar of lessons (whole chapters, used
  until 1871), the 1922 revised tables, or the psalms.
- **References only.** No verse counts, so open-ended lessons say `-end`.
- **Any year from 0001 to 9999** gets the same table, though the Church of England used it from
  1872.

## Data source and license

The table is in the public domain: it was enacted as the Schedule to the Prayer Book (Tables of
Lessons) Act 1871 and printed in prayer books from 1872, and it is a list of chapter and verse
numbers. It was built from the Act as published on
[legislation.gov.uk](https://www.legislation.gov.uk/ukpga/Vict/34-35/37/enacted), checked cell by
cell against [Lynda Howell's transcription](https://www.eskimo.com/~lhowell/bcp1662/info/calendar.html),
and every disagreement was settled from scans of printed prayer books. The common online
transcription (spagosx/1662-BCP-Lectionary) has typos the printed table does not, such as
Genesis 17:19 for Genesis 17:9 on January 1; it was used only as a cross-check.
[data/NOTICE.md](data/NOTICE.md) gives the sources, the license, the file format and every
correction.

The data lives in [data/bcp-1871-lessons.tsv](data/bcp-1871-lessons.tsv), byte-identical to
blood-lectionary's copy. The crate embeds it at compile time with `include_str!`, so the binary
and the library need no file at runtime, and a test checks that the embedded table matches the
file.

## Related

[Scholion Bible](https://scholionbible.com) is a free study Bible.

## Other Rust church libraries

- [rust-versification](https://github.com/coreyhaines31/rust-versification): a versification mapper that converts Bible references between numbering systems
- [rust-cross-references](https://github.com/coreyhaines31/rust-cross-references): looks up public-domain Treasury of Scripture Knowledge cross references for a verse
- [rust-strongs](https://github.com/coreyhaines31/rust-strongs): looks up public-domain Strong's Hebrew and Greek dictionary entries by number
- [rust-liturgical-calendar](https://github.com/coreyhaines31/rust-liturgical-calendar): computes Western church-year dates and seasons for a given year

## License

The code is MIT licensed; see [LICENSE](LICENSE). The data in `data/` is public domain and is
not covered by the MIT license; see [data/NOTICE.md](data/NOTICE.md).
