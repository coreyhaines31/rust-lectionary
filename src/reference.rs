//! Bible references as the table writes them, such as `Genesis 1:20-2:3` or `Ezra 1; Ezra 3`.
//! References only: this module knows chapter and verse numbers, never verse text.

use std::fmt;

use serde::Serialize;

/// A continuous run of verses in one book, such as Genesis 1:20-2:3.
///
/// Verses are inclusive. `end_verse` is `None` (JSON `null`) when the passage runs to the end
/// of `end_chapter`, which is how the table writes it ("Genesis 17:9-end"); the library has no
/// verse counts.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize)]
pub struct Passage {
    pub book: String,
    pub start_chapter: u32,
    pub start_verse: u32,
    pub end_chapter: u32,
    pub end_verse: Option<u32>,
}

/// A reference that [`parse_reference`] cannot read; `reason` says why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BadReference {
    /// The text as given.
    pub input: String,
    pub reason: String,
}

impl fmt::Display for BadReference {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "invalid reference \"{}\": {}", self.input, self.reason)
    }
}

impl std::error::Error for BadReference {}

/// Books that have one chapter; the table names them without a chapter, as "Jude".
fn single_chapter(book: &str) -> bool {
    matches!(book, "Obadiah" | "Philemon" | "2 John" | "3 John" | "Jude")
}

impl Passage {
    /// True when the passage is whole chapters, from verse 1 to the end of a chapter.
    pub fn whole_chapters(&self) -> bool {
        self.start_verse == 1 && self.end_verse.is_none()
    }
}

/// The passage as readable text: "Isaiah 60", "Job 25-26", "Genesis 17:9-end",
/// "Genesis 1:1-19", "Genesis 1:20-2:3", "Malachi 3:13-4:end", "2 Corinthians 7:1" or "Jude".
impl fmt::Display for Passage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let b = &self.book;
        let (c1, v1, c2) = (self.start_chapter, self.start_verse, self.end_chapter);
        let one_chapter = c1 == c2;
        match self.end_verse {
            None if self.whole_chapters() && one_chapter && c1 == 1 && single_chapter(b) => {
                write!(f, "{b}")
            }
            None if self.whole_chapters() && one_chapter => write!(f, "{b} {c1}"),
            None if self.whole_chapters() => write!(f, "{b} {c1}-{c2}"),
            None if one_chapter => write!(f, "{b} {c1}:{v1}-end"),
            None => write!(f, "{b} {c1}:{v1}-{c2}:end"),
            Some(v2) if one_chapter && v1 == v2 => write!(f, "{b} {c1}:{v1}"),
            Some(v2) if one_chapter => write!(f, "{b} {c1}:{v1}-{v2}"),
            Some(v2) => write!(f, "{b} {c1}:{v1}-{c2}:{v2}"),
        }
    }
}

/// Passages joined with "; ", the same text [`parse_reference`] reads.
pub fn format_reference(passages: &[Passage]) -> String {
    passages
        .iter()
        .map(Passage::to_string)
        .collect::<Vec<_>>()
        .join("; ")
}

/// Reads an unsigned decimal number that fills `s`; chapters and verses start at 1.
fn number(s: &str, input: &str) -> Result<u32, BadReference> {
    let bad = |reason: String| BadReference {
        input: input.to_owned(),
        reason,
    };
    if s.is_empty() {
        return Err(bad("expected a number".into()));
    }
    if !s.bytes().all(|c| c.is_ascii_digit()) {
        return Err(bad(format!("\"{s}\" is not a number")));
    }
    match s.parse::<u32>() {
        Err(_) => Err(bad(format!("\"{s}\" is too large"))),
        Ok(0) => Err(bad("chapters and verses start at 1".into())),
        Ok(n) => Ok(n),
    }
}

/// A chapter, or a chapter and verse ("3" or "3:20"); verse `None` means none was given.
fn chapter_verse(s: &str, input: &str) -> Result<(u32, Option<u32>), BadReference> {
    match s.split(':').collect::<Vec<_>>()[..] {
        [c] => Ok((number(c, input)?, None)),
        [c, v] => Ok((number(c, input)?, Some(number(v, input)?))),
        _ => Err(BadReference {
            input: input.to_owned(),
            reason: format!("\"{s}\" has more than one ':'"),
        }),
    }
}

/// Parses one passage, such as "Genesis 1:20-2:3" or "Jude".
pub fn parse_passage(text: &str) -> Result<Passage, BadReference> {
    let bad = |reason: &str| BadReference {
        input: text.to_owned(),
        reason: reason.to_owned(),
    };
    let s = text.trim();
    let (book, tail) = match s.rsplit_once(' ') {
        Some((book, tail)) if tail.starts_with(|c: char| c.is_ascii_digit()) => (book.trim(), tail),
        _ => {
            // A whole one-chapter book: "Jude", "2 John".
            if !single_chapter(s) {
                return Err(bad("expected a book followed by a chapter"));
            }
            return Ok(Passage {
                book: s.to_owned(),
                start_chapter: 1,
                start_verse: 1,
                end_chapter: 1,
                end_verse: None,
            });
        }
    };
    if book.is_empty() {
        return Err(bad("missing the book name"));
    }
    let book = book.to_owned();
    let range: Vec<&str> = tail.split('-').collect();
    let (c1, v1) = match range[..] {
        [left] | [left, _] => chapter_verse(left, text)?,
        _ => return Err(bad("more than one '-'")),
    };
    let p = match (v1, range.get(1).copied()) {
        // "3" is the whole chapter.
        (None, None) => Passage {
            book,
            start_chapter: c1,
            start_verse: 1,
            end_chapter: c1,
            end_verse: None,
        },
        // "7:1" is a single verse.
        (Some(v1), None) => Passage {
            book,
            start_chapter: c1,
            start_verse: v1,
            end_chapter: c1,
            end_verse: Some(v1),
        },
        // "25-26" is whole chapters.
        (None, Some(right)) => Passage {
            book,
            start_chapter: c1,
            start_verse: 1,
            end_chapter: number(right, text)?,
            end_verse: None,
        },
        (Some(v1), Some("end")) => Passage {
            book,
            start_chapter: c1,
            start_verse: v1,
            end_chapter: c1,
            end_verse: None,
        },
        (Some(v1), Some(right)) if right.contains(':') => {
            let [c2, v2] = right.split(':').collect::<Vec<_>>()[..] else {
                return Err(BadReference {
                    input: text.to_owned(),
                    reason: format!("\"{right}\" has more than one ':'"),
                });
            };
            Passage {
                book,
                start_chapter: c1,
                start_verse: v1,
                end_chapter: number(c2, text)?,
                end_verse: if v2 == "end" {
                    None
                } else {
                    Some(number(v2, text)?)
                },
            }
        }
        (Some(v1), Some(right)) => Passage {
            book,
            start_chapter: c1,
            start_verse: v1,
            end_chapter: c1,
            end_verse: Some(number(right, text)?),
        },
    };
    let backwards =
        matches!(p.end_verse, Some(v2) if p.end_chapter == p.start_chapter && v2 < p.start_verse);
    if p.end_chapter < p.start_chapter || backwards {
        return Err(bad("the passage ends before it starts"));
    }
    Ok(p)
}

/// Parses passages joined with "; ", such as "Ezra 1; Ezra 3".
pub fn parse_reference(text: &str) -> Result<Vec<Passage>, BadReference> {
    text.split(';').map(parse_passage).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passage(book: &str, c1: u32, v1: u32, c2: u32, v2: Option<u32>) -> Passage {
        Passage {
            book: book.into(),
            start_chapter: c1,
            start_verse: v1,
            end_chapter: c2,
            end_verse: v2,
        }
    }

    #[test]
    fn parses_each_reference_shape() {
        let p = |t| parse_passage(t).unwrap();
        assert_eq!(p("Isaiah 60"), passage("Isaiah", 60, 1, 60, None));
        assert_eq!(p("Job 25-26"), passage("Job", 25, 1, 26, None));
        assert_eq!(p("Genesis 17:9-end"), passage("Genesis", 17, 9, 17, None));
        assert_eq!(p("Genesis 1:1-19"), passage("Genesis", 1, 1, 1, Some(19)));
        assert_eq!(p("Genesis 1:20-2:3"), passage("Genesis", 1, 20, 2, Some(3)));
        assert_eq!(p("Hosea 11:1-12:6").end_verse, Some(6));
        assert_eq!(p("Wisdom 6:22-7:end"), passage("Wisdom", 6, 22, 7, None));
        assert_eq!(
            p("2 Corinthians 7:1"),
            passage("2 Corinthians", 7, 1, 7, Some(1))
        );
        assert_eq!(p("Jude"), passage("Jude", 1, 1, 1, None));
        assert_eq!(p("2 John").book, "2 John");
        assert_eq!(p("  Isaiah 60 "), passage("Isaiah", 60, 1, 60, None));
    }

    #[test]
    fn formats_what_it_parses() {
        for text in [
            "Isaiah 60",
            "Job 25-26",
            "Genesis 17:9-end",
            "Genesis 1:1-19",
            "Genesis 1:20-2:3",
            "Wisdom 6:22-7:end",
            "2 Corinthians 7:1",
            "Jude",
            "1 Samuel 24:1-25:1",
            "Malachi 3:13-4:end",
        ] {
            assert_eq!(parse_passage(text).unwrap().to_string(), text);
        }
        // A whole-chapter verse range collapses to the chapter, and chapter 1 of a
        // one-chapter book to the book.
        assert_eq!(
            parse_passage("Isaiah 60:1-end").unwrap().to_string(),
            "Isaiah 60"
        );
        assert_eq!(parse_passage("Jude 1").unwrap().to_string(), "Jude");
    }

    #[test]
    fn splits_references_with_several_passages() {
        let ps = parse_reference("Ezra 1; Ezra 3").unwrap();
        assert_eq!(ps.len(), 2);
        assert_eq!((ps[0].start_chapter, ps[1].start_chapter), (1, 3));
        assert_eq!(format_reference(&ps), "Ezra 1; Ezra 3");
    }

    #[test]
    fn refuses_references_it_cannot_read() {
        for (text, reason) in [
            ("Genesis", "expected a book followed by a chapter"),
            ("", "expected a book followed by a chapter"),
            ("17:9", "expected a book followed by a chapter"),
            ("Genesis 0", "chapters and verses start at 1"),
            ("Genesis 1:x", "\"x\" is not a number"),
            ("Genesis 1:", "expected a number"),
            ("Genesis 3:5-2", "the passage ends before it starts"),
            ("Genesis 4-2", "the passage ends before it starts"),
            ("Genesis 1-2-3", "more than one '-'"),
            ("Genesis 1:2:3", "\"1:2:3\" has more than one ':'"),
            ("Genesis 1:2-3:4:5", "\"3:4:5\" has more than one ':'"),
            ("Genesis 99999999999", "\"99999999999\" is too large"),
        ] {
            let e = parse_passage(text).expect_err(text);
            assert_eq!(e.reason, reason, "{text}");
            assert_eq!(e.input, text);
        }
        assert!(parse_reference("Ezra 1; Ezra").is_err());
    }
}
