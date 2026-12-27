//! `lectionary`: print the Morning and Evening Prayer lessons appointed for a date, as
//! references only.

use std::io::Write;
use std::process::ExitCode;

use lectionary::{BadDate, Lesson, Readings};
use serde::Serialize;

const USAGE: &str = "Usage: lectionary [OPTIONS] [YYYY-MM-DD]";

const HELP: &str = "\
Print the Morning and Evening Prayer lessons appointed for a date (references only).

Usage: lectionary [OPTIONS] [YYYY-MM-DD]

Arguments:
  [YYYY-MM-DD]  The date to look up

Options:
      --json             Print JSON instead of text
      --month <YYYY-MM>  List every day of a month instead of one date
  -h, --help             Print help
  -V, --version          Print version

Examples:
  lectionary 2026-12-25
  lectionary --json 2026-01-06
  lectionary --month 2026-12

The table is the 1871 Table of Lessons printed in the Calendar of the 1662 Book of
Common Prayer, not the Revised Common Lectionary. It covers fixed dates and the proper
lessons of fixed holy days; Sundays and moveable feasts have their own lessons, which this
tool does not compute. Lessons marked * are proper lessons for the day's holy day.
Exit status: 0 on success, 2 on bad input.
";

/// The long options a mistyped flag may be corrected to, in declaration order.
const LONG_OPTIONS: [&str; 2] = ["json", "month"];

/// The parsed command line.
#[derive(Debug, Default)]
struct Args {
    json: bool,
    month: Option<String>,
    date: Option<String>,
}

/// What the command line asks for.
#[derive(Debug)]
enum Command {
    Help,
    Version,
    Run(Args),
}

/// Why the program could not print the lessons. Every variant exits 2.
#[derive(Debug)]
enum Failure {
    /// A command line that does not parse; the text is the whole message, usage included.
    Usage(String),
    /// A command line that names neither or both of a date and `--month`.
    Args(&'static str),
    Date(BadDate),
}

impl From<BadDate> for Failure {
    fn from(e: BadDate) -> Self {
        Failure::Date(e)
    }
}

/// A usage error: the problem, an optional tip, and the usage line.
fn usage_error(problem: &str, tip: Option<String>) -> Failure {
    let tip = tip.map(|t| format!("  tip: {t}\n\n")).unwrap_or_default();
    Failure::Usage(format!(
        "error: {problem}\n\n{tip}{USAGE}\n\nFor more information, try '--help'.\n"
    ))
}

/// An unknown flag (`--name` or `-s`, as written), with a suggestion when a long option is
/// spelled like it.
fn unknown_flag(flag: &str) -> Failure {
    let tip = match suggest(flag) {
        Some(option) => format!("a similar argument exists: '--{option}'"),
        None => format!("to pass '{flag}' as a value, use '-- {flag}'"),
    };
    usage_error(&format!("unexpected argument '{flag}' found"), Some(tip))
}

/// The long option closest to `flag` without its leading dashes, within an edit budget that
/// grows with the name's length: none up to two bytes, two edits up to six, three beyond. The
/// option itself is offered only when the dashes were wrong (`---json`). Ties keep declaration
/// order.
fn suggest(flag: &str) -> Option<&'static str> {
    let name = flag.trim_start_matches('-');
    let wrong_dashes = flag != format!("--{name}");
    let budget = match name.len() {
        0 => return None,
        1..=2 => 0,
        3..=6 => 2,
        _ => 3,
    };
    LONG_OPTIONS
        .iter()
        .filter(|&&option| wrong_dashes || option != name)
        .map(|&option| (edit_distance(name.as_bytes(), option.as_bytes()), option))
        .filter(|&(d, _)| d <= budget)
        .min_by_key(|&(d, _)| d)
        .map(|(_, option)| option)
}

/// Insert, delete, substitute and adjacent-transposition distance (optimal string alignment).
fn edit_distance(a: &[u8], b: &[u8]) -> usize {
    let mut rows = vec![(0..=b.len()).collect::<Vec<_>>()];
    for i in 1..=a.len() {
        let mut row = vec![i; b.len() + 1];
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            row[j] = (rows[i - 1][j] + 1)
                .min(row[j - 1] + 1)
                .min(rows[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                row[j] = row[j].min(rows[i - 2][j - 2] + 1);
            }
        }
        rows.push(row);
    }
    rows[a.len()][b.len()]
}

/// Parses the arguments after the program name, left to right. `--help` and `--version` win
/// as soon as they are reached; an error in an earlier argument wins over them.
fn parse_args(argv: impl IntoIterator<Item = String>) -> Result<Command, Failure> {
    let mut args = Args::default();
    let mut argv = argv.into_iter();
    let mut only_positional = false;
    while let Some(arg) = argv.next() {
        if only_positional || arg == "-" || !arg.starts_with('-') {
            if args.date.is_some() {
                return Err(usage_error(
                    &format!("unexpected argument '{arg}' found"),
                    None,
                ));
            }
            args.date = Some(arg);
        } else if arg == "--" {
            only_positional = true;
        } else if let Some(body) = arg.strip_prefix("--") {
            let (name, value) = match body.split_once('=') {
                Some((name, value)) => (name, Some(value)),
                None => (body, None),
            };
            // `--=x` has no name to show, so the whole argument stands for it.
            let flag = if name.is_empty() {
                arg.clone()
            } else {
                format!("--{name}")
            };
            match name {
                "json" | "help" | "version" => {
                    if let Some(value) = value {
                        return Err(usage_error(
                            &format!(
                                "unexpected value '{value}' for '{flag}' found; no more were expected"
                            ),
                            None,
                        ));
                    }
                    match name {
                        "help" => return Ok(Command::Help),
                        "version" => return Ok(Command::Version),
                        _ => args.json = true,
                    }
                }
                "month" => {
                    let Some(value) = value.map(str::to_owned).or_else(|| argv.next()) else {
                        return Err(usage_error(
                            "a value is required for '--month <YYYY-MM>' but none was supplied",
                            None,
                        ));
                    };
                    if args.month.is_some() {
                        return Err(usage_error(
                            "the argument '--month <YYYY-MM>' cannot be used multiple times",
                            None,
                        ));
                    }
                    args.month = Some(value);
                }
                _ => return Err(unknown_flag(&flag)),
            }
        } else {
            // A cluster of short flags, such as `-hV`: every letter must be known, and the
            // first one wins.
            let mut first = None;
            for c in arg[1..].chars() {
                let command = match c {
                    'h' => Command::Help,
                    'V' => Command::Version,
                    _ => return Err(unknown_flag(&format!("-{c}"))),
                };
                first.get_or_insert(command);
            }
            if let Some(command) = first {
                return Ok(command);
            }
        }
    }
    Ok(Command::Run(args))
}

/// The JSON for `--month`.
#[derive(Serialize)]
struct MonthReadings<'a> {
    month: &'a str,
    days: Vec<Readings>,
}

/// A lesson for text output: its reference, with `*` in front when it is proper.
fn mark(l: &Lesson) -> String {
    if l.proper {
        format!("*{}", l.reference)
    } else {
        l.reference.clone()
    }
}

/// The text for one date, as `lectionary 2026-12-25` prints it.
fn format_day(r: &Readings) -> String {
    let mut out = r.date.clone();
    if let Some(h) = &r.holy_day {
        out += &format!("  {h}");
    }
    out += "\nMorning Prayer\n";
    out += &format!("  First Lesson:   {}\n", mark(&r.morning.first));
    out += &format!("  Second Lesson:  {}\n", mark(&r.morning.second));
    out += "Evening Prayer\n";
    out += &format!("  First Lesson:   {}\n", mark(&r.evening.first));
    out += &format!("  Second Lesson:  {}\n", mark(&r.evening.second));
    let lessons = [
        &r.morning.first,
        &r.morning.second,
        &r.evening.first,
        &r.evening.second,
    ];
    if lessons.iter().any(|l| l.proper) {
        out += "* proper lesson for the holy day\n";
    }
    out
}

/// The text for a month, one block per day, as `lectionary --month 2026-12` prints it.
fn format_month(days: &[Readings]) -> String {
    let mut out = String::new();
    for r in days {
        out += &r.date;
        if let Some(h) = &r.holy_day {
            out += &format!("  {h}");
        }
        out += &format!(
            "\n  Morning: {} | {}\n",
            mark(&r.morning.first),
            mark(&r.morning.second)
        );
        out += &format!(
            "  Evening: {} | {}\n",
            mark(&r.evening.first),
            mark(&r.evening.second)
        );
    }
    if days.iter().any(|r| r.holy_day.is_some()) {
        out += "* proper lesson for the holy day\n";
    }
    out
}

/// Compact JSON and a newline, as `--json` prints it.
fn to_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string(value).expect("readings always serialize") + "\n"
}

/// What the program prints for parsed arguments, or why they are refused.
fn render(a: Args) -> Result<String, Failure> {
    match (a.month, a.date) {
        (Some(_), Some(_)) => Err(Failure::Args("give either a date or --month, not both")),
        (Some(m), None) => {
            let days = lectionary::lookup_month(&m)?;
            Ok(if a.json {
                to_json(&MonthReadings {
                    month: m.trim(),
                    days,
                })
            } else {
                format_month(&days)
            })
        }
        (None, Some(d)) => {
            let r = lectionary::lookup(&d)?;
            Ok(if a.json { to_json(&r) } else { format_day(&r) })
        }
        (None, None) => Err(Failure::Args(
            "missing a date (YYYY-MM-DD) or --month YYYY-MM; try --help",
        )),
    }
}

fn main() -> ExitCode {
    let argv = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned());
    let text = match parse_args(argv).and_then(|command| match command {
        Command::Help => Ok(HELP.to_owned()),
        Command::Version => Ok(format!("{}\n", env!("CARGO_PKG_VERSION"))),
        Command::Run(args) => render(args),
    }) {
        Ok(text) => text,
        Err(failure) => {
            match failure {
                Failure::Usage(message) => eprint!("{message}"),
                Failure::Args(reason) => eprintln!("lectionary: {reason}"),
                Failure::Date(e) => eprintln!("lectionary: {e}"),
            }
            return ExitCode::from(2);
        }
    };
    let mut stdout = std::io::stdout().lock();
    match stdout
        .write_all(text.as_bytes())
        .and_then(|()| stdout.flush())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::from(1),
    }
}
