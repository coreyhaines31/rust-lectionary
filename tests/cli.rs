//! Runs the `lectionary` binary as a user would: output shapes, refusals and exit codes.

use std::process::{Command, Output};

use serde_json::Value;

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_lectionary"))
        .args(args)
        .output()
        .expect("the binary runs")
}

/// Runs `args`, requires exit 0 and no stderr, and returns stdout.
#[track_caller]
fn stdout(args: &[&str]) -> String {
    let out = run(args);
    assert_eq!(out.status.code(), Some(0), "{args:?}: {out:?}");
    assert!(out.stderr.is_empty(), "{args:?}: {out:?}");
    String::from_utf8(out.stdout).unwrap()
}

/// Runs `args`, requires exit 2 and no stdout, and returns stderr.
#[track_caller]
fn refused(args: &[&str]) -> String {
    let out = run(args);
    assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
    assert!(out.stdout.is_empty(), "{args:?}: {out:?}");
    String::from_utf8(out.stderr).unwrap()
}

#[track_caller]
fn json(args: &[&str]) -> Value {
    let text = stdout(args);
    assert!(
        text.ends_with("}\n") && !text.contains("\n{"),
        "one compact line: {text}"
    );
    serde_json::from_str(&text).unwrap()
}

#[test]
fn prints_a_date_as_text() {
    assert_eq!(
        stdout(&["2026-12-25"]),
        "2026-12-25  Nativity of Christ
Morning Prayer
  First Lesson:   *Isaiah 9:1-7
  Second Lesson:  *Luke 2:1-14
Evening Prayer
  First Lesson:   *Isaiah 7:10-16
  Second Lesson:  *Titus 3:4-8
* proper lesson for the holy day
"
    );
}

#[test]
fn an_ordinary_day_has_no_holy_day_or_proper_note() {
    assert_eq!(
        stdout(&["2028-02-29"]),
        "2028-02-29
Morning Prayer
  First Lesson:   Leviticus 19:1-18
  Second Lesson:  Matthew 7
Evening Prayer
  First Lesson:   Leviticus 19:30-20:8
  Second Lesson:  Romans 12
"
    );
}

#[test]
fn marks_only_the_proper_lessons() {
    let text = stdout(&["2026-02-24"]);
    assert!(text.starts_with("2026-02-24  St. Matthias\n"));
    assert!(
        text.contains("  First Lesson:   *1 Samuel 2:27-35\n  Second Lesson:  Mark 1:21-end\n")
    );
    assert!(text.ends_with("* proper lesson for the holy day\n"));
}

#[test]
fn prints_a_date_as_json() {
    let v = json(&["--json", "2026-01-06"]);
    assert_eq!(v["date"], "2026-01-06");
    assert_eq!(v["holy_day"], "Epiphany");
    assert_eq!(v["morning"]["first"]["reference"], "Isaiah 60");
    assert_eq!(v["morning"]["first"]["proper"], true);
    let p = &v["evening"]["second"]["passages"][0];
    assert_eq!(p["book"], "John");
    assert_eq!(p["end_verse"], 11);
    // The flag can come after the date too.
    assert_eq!(json(&["2026-01-06", "--json"]), v);
}

#[test]
fn json_keeps_the_field_order_and_shape() {
    let text = stdout(&["--json", "2026-01-01"]);
    assert!(text.starts_with(
        r#"{"date":"2026-01-01","holy_day":"Circumcision","morning":{"first":{"reference":"Genesis 17:9-end","proper":true,"passages":[{"book":"Genesis","start_chapter":17,"start_verse":9,"end_chapter":17,"end_verse":null}]},"second":"#
    ));
}

#[test]
fn prints_an_ordinary_days_holy_day_and_open_end_as_null() {
    let v = json(&["--json", "2026-01-03"]);
    assert!(v["holy_day"].is_null());
    assert!(v["morning"]["first"]["passages"][0]["end_verse"].is_null());
    assert_eq!(v["morning"]["first"]["proper"], false);
}

#[test]
fn prints_a_month() {
    let text = stdout(&["--month", "2028-02"]);
    assert!(text.starts_with("2028-02-01\n  Morning: Genesis 46:26-47:12 | Matthew 18:1-20\n"));
    assert!(text.contains("2028-02-02  Purification of the Virgin Mary\n  Morning: *Exodus 13:1-16 | Matthew 18:21-19:2\n"));
    assert!(text.contains("2028-02-29\n  Morning: Leviticus 19:1-18 | Matthew 7\n"));
    assert!(text.ends_with("\n* proper lesson for the holy day\n"));
    assert_eq!(
        text.lines().filter(|l| l.starts_with("2028-02-")).count(),
        29
    );
    assert_eq!(
        stdout(&["--month=2026-02"])
            .lines()
            .filter(|l| l.starts_with("2026-"))
            .count(),
        28
    );
}

#[test]
fn prints_a_month_as_json() {
    let v = json(&["--json", "--month", " 2026-12 "]);
    assert_eq!(v["month"], "2026-12");
    assert_eq!(v["days"].as_array().unwrap().len(), 31);
    assert_eq!(v["days"][30]["date"], "2026-12-31");
    assert_eq!(v["days"][24]["holy_day"], "Nativity of Christ");
}

#[test]
fn prints_help_and_version() {
    let help = stdout(&["--help"]);
    assert!(help.starts_with("Print the Morning and Evening Prayer lessons"));
    assert!(help.contains("\nUsage: lectionary [OPTIONS] [YYYY-MM-DD]\n"));
    assert!(help.contains("not the Revised Common Lectionary"));
    assert_eq!(stdout(&["-h"]), help);
    // Help wins over anything after it, but not over an error before it.
    assert_eq!(stdout(&["2026-13-01", "--help", "--bogus"]), help);
    assert_eq!(stdout(&["--version"]), "0.1.0\n");
    assert_eq!(stdout(&["-V"]), "0.1.0\n");
    assert_eq!(stdout(&["-Vh"]), "0.1.0\n");
    assert!(refused(&["--bogus", "--help"]).contains("'--bogus'"));
}

#[test]
fn refuses_bad_dates() {
    assert_eq!(
        refused(&["2026-02-29"]),
        "lectionary: invalid date \"2026-02-29\": 2026 is not a leap year, so February has 28 days\n"
    );
    assert_eq!(
        refused(&["2026-13-01"]),
        "lectionary: invalid date \"2026-13-01\": the month must be from 01 to 12\n"
    );
    assert_eq!(
        refused(&["not-a-date"]),
        "lectionary: invalid date \"not-a-date\": expected YYYY-MM-DD, such as 2026-12-25\n"
    );
    assert_eq!(
        refused(&["--month", "2026-1"]),
        "lectionary: invalid date \"2026-1\": expected YYYY-MM, such as 2026-12\n"
    );
    // After `--`, a flag-like word is a date.
    assert!(refused(&["--", "--json"]).contains("invalid date \"--json\""));
}

#[test]
fn refuses_missing_or_conflicting_arguments() {
    let missing = "lectionary: missing a date (YYYY-MM-DD) or --month YYYY-MM; try --help\n";
    assert_eq!(refused(&[]), missing);
    assert_eq!(refused(&["--json"]), missing);
    assert_eq!(
        refused(&["--month", "2026-12", "2026-12-25"]),
        "lectionary: give either a date or --month, not both\n"
    );
}

#[test]
fn refuses_command_lines_that_do_not_parse() {
    let usage =
        "\n\nUsage: lectionary [OPTIONS] [YYYY-MM-DD]\n\nFor more information, try '--help'.\n";
    assert_eq!(
        refused(&["--bogus"]),
        format!(
            "error: unexpected argument '--bogus' found\n\n  tip: to pass '--bogus' as a value, use '-- --bogus'{usage}"
        )
    );
    assert_eq!(
        refused(&["--jso", "2026-01-01"]),
        format!(
            "error: unexpected argument '--jso' found\n\n  tip: a similar argument exists: '--json'{usage}"
        )
    );
    assert_eq!(
        refused(&["2026-12-25", "2026-12-26"]),
        format!("error: unexpected argument '2026-12-26' found{usage}")
    );
    assert_eq!(
        refused(&["--month"]),
        format!("error: a value is required for '--month <YYYY-MM>' but none was supplied{usage}")
    );
    assert_eq!(
        refused(&["--month", "2026-12", "--month", "2026-11"]),
        format!("error: the argument '--month <YYYY-MM>' cannot be used multiple times{usage}")
    );
    assert_eq!(
        refused(&["--json=1", "2026-01-01"]),
        format!("error: unexpected value '1' for '--json' found; no more were expected{usage}")
    );
    assert!(refused(&["-hx"]).starts_with("error: unexpected argument '-x' found\n"));
}

#[test]
fn suggests_the_closest_option_for_a_typo() {
    let tip = |flag: &str| {
        let err = refused(&[flag]);
        err.lines()
            .find(|l| l.starts_with("  tip: "))
            .unwrap()
            .to_owned()
    };
    assert_eq!(tip("--mnth"), "  tip: a similar argument exists: '--month'");
    assert_eq!(tip("--josn"), "  tip: a similar argument exists: '--json'");
    // A tie goes to the option declared first.
    assert_eq!(tip("--mon"), "  tip: a similar argument exists: '--json'");
    // Two bytes or fewer get no guess.
    assert_eq!(
        tip("--js"),
        "  tip: to pass '--js' as a value, use '-- --js'"
    );
    assert_eq!(tip("---json"), "  tip: a similar argument exists: '--json'");
    // --help and --version are never suggested.
    assert_eq!(
        tip("--hel"),
        "  tip: to pass '--hel' as a value, use '-- --hel'"
    );
}
