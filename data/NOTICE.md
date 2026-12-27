# Data notice: the 1871 Table of Lessons

`bcp-1871-lessons.tsv` lists the first and second lessons appointed for Morning and Evening
Prayer on each day of the year by the **Table of Lessons in the Calendar of the 1662 Book of
Common Prayer, as revised in 1871**. It holds Bible references only, no Bible text.

It is not the Revised Common Lectionary, and it contains nothing from the Revised Common
Lectionary or from any other modern, copyrighted lectionary.

## License

The table is in the public domain. It was enacted as the Schedule to the Prayer Book (Tables
of Lessons) Act 1871 (34 & 35 Vict. c. 37) and printed in editions of the Book of Common
Prayer from 1872. A list of chapter and verse numbers is factual data, and the 1871 text is
more than 150 years old. In the United Kingdom the text of the Book of Common Prayer is also
subject to rights the Crown holds in perpetuity; this file contains no prayer book text, only
the numbers of the lessons it appoints. The MIT license on the code in this repository does not
apply to this file.

## Sources

The table was built from the Act and checked against two independent transcriptions:

1. The Prayer Book (Tables of Lessons) Act 1871 as enacted, Schedule, Second Part: the "Table
   of Daily First and Second Lessons" and the "Table of Proper Lessons" for holy days, from
   https://www.legislation.gov.uk/ukpga/Vict/34-35/37/enacted. The site's text of this Act
   has OCR errors, such as `i` read for `l` in Roman numerals.
2. Lynda M. Howell's transcription of "The Calendar, with the Table of Lessons (The New
   Lectionary, introduced in 1871)", https://www.eskimo.com/~lhowell/bcp1662/info/calendar.html,
   typed from printed prayer books.

Every cell where the two disagreed was resolved from the printed calendar and Table of Proper
Lessons in a scanned copy of Alfred Barry's *Teacher's Prayer Book* (Eyre & Spottiswoode,
1880s; http://assets.newscriptorium.com/anglican/bcp/teachers01tables.pdf), and in a few
cases from the 1880 Eyre & Spottiswoode and 1900 SPCK printings on archive.org
(`bookcommonprayer00chur`, `bookofcommonpray00lond`). Each column was then checked for
continuity: every daily lesson starts where the previous one stopped, except where the table
deliberately skips verses.

The transcription at https://github.com/spagosx/1662-BCP-Lectionary (no license) is a scrape of
source 2. It was used only as a cross-check, and none of its files are copied here.

## What the table contains

- One line for every calendar date, January 1 to December 31, including February 29.
- The daily course of lessons, which reads most of the Old Testament once a year (with
  Wisdom, Ecclesiasticus and Baruch in late October and November) and the New Testament twice.
- The proper lessons of the 24 fixed holy days (the Circumcision, the Epiphany, the apostles'
  and evangelists' days, Christmas Day and the days after it, All Saints and others), which the
  printed calendar places on those dates. The Act leaves those dates blank in its daily table
  and gives their lessons in the Table of Proper Lessons; where that table appoints only first
  lessons, the second lessons come from the daily course, as in the printed calendar.
- February 29 has its own lessons (Leviticus 19:1-18, Matthew 7, Leviticus 19:30-20:8,
  Romans 12), which are read only in a leap year. St. Matthias stays on February 24.

It does not contain the proper lessons for Sundays or for moveable holy days (Ash Wednesday,
Holy Week, Easter Week, Ascension Day, Whitsun Week), which depend on the date of Easter and
take the place of the calendar's lessons on those days.

## How references are written

The printed table writes "Genesis 1 to v. 20" for a lesson that stops before verse 20: the
next lesson begins at verse 20. This file converts every such end to the last verse read, so
"Genesis 1 to v. 20" becomes `Genesis 1:1-19`. Online copies that keep the printed number, such
as the spagosx transcription, overlap the next lesson by one verse.

A lesson that starts at a verse and runs to the end of the chapter is written with `-end`, as
the table gives no closing verse and this data carries no verse counts: `Genesis 17:9-end`,
`Malachi 3:13-4:end`. The table was made for the Authorized (King James) Version, so chapter
and verse numbers follow it, including in the Apocrypha.

## Line format

Tab-separated, one line per date, 366 lines:

```
MM-DD <TAB> holy day <TAB> morning first <TAB> morning second <TAB> evening first <TAB> evening second
```

The holy day is empty on ordinary days. A lesson starting with `*` is a proper lesson for the
holy day. A lesson made of passages that are not contiguous joins them with `; `, as in
`Ezra 1; Ezra 3`. The reference forms are:

| Form | Example |
| --- | --- |
| Whole chapter | `Isaiah 60` |
| Whole chapters | `Job 25-26` |
| Verse to verse | `Genesis 1:1-19` |
| Across chapters | `Genesis 1:20-2:3` |
| To the end of the chapter | `Genesis 17:9-end` |
| To the end of a later chapter | `Wisdom 6:22-7:end` |
| One verse | `2 Corinthians 7:1` |
| One-chapter book | `Jude` |

The crate embeds this file at compile time with `include_str!` (see `src/table.rs`), so the
library and the CLI need no data file at runtime.

## Corrections to the online transcriptions

Source 2, and therefore the spagosx files, differ from the printed table at these places. This
file follows the Act and the printed calendar:

| Date | Lesson | Printed table | Online transcription |
| --- | --- | --- | --- |
| Jan 1 | Morning 1 | Genesis 17 v. 9 | Genesis 17:19 |
| Jan 27 | Evening 1 | Genesis 41 to v. 17 | Genesis 49:1-17 |
| Feb 13 | Evening 1 | Exodus 15 to v. 22 | Exodus 115:1-22 |
| Feb 15 | Morning 2 | Matthew 25 v. 31 | Matthew 25:3 |
| Mar 28 | Morning 2 | Luke 3 to v. 23 | Luke 3:23 |
| Apr 15 | Evening 2 | Galatians 5 v. 13 | Galatians 2:13 |
| Apr 16 | Evening 1 | 1 Samuel 2 to v. 21 | 1 Samuel 2 |
| May 21 | Morning 1 | 1 Kings 12 v. 25 to 13 v. 11 | 1 Kings 12:35 |
| Jul 7 | Morning 2 | Acts 13 v. 26 | Acts 1:26 |
| Jul 12 | Evening 1 | Job 31 v. 13 | Job 34:13 |
| Aug 13 | Morning 2 | Romans 11 to v. 25 | Romans 11:25 |
| Oct 12 | Evening 1 | Habakkuk 2 | Habakkuk 3 |
| Oct 14 | Evening 2 | Luke 11 v. 29 | Luke 11:1-29 |
| Oct 16 | Evening 1 | Haggai 2 v. 10 | Ecclus. 2:10 (spagosx) |
| Oct 18 | Evening 1 | Ecclus. 38 to v. 15 | Zechariah 38:1-15 (spagosx) |
| Oct 30 | Evening 1 | Wisdom 6 v. 22 to 7 v. 15 | Wisdom 6:22-7 |
| Nov 1 | Morning 2 | Hebrews 11 v. 33 & 12 to v. 7 | Hebrews 11:38-12:7 |
| Nov 3 | Evening 1 | Wisdom 17 | Ecclus. 17 |
| Nov 9 | Morning 2 | Hebrews 2 & 3 to v. 7 | Hebrews 2 & 3:7 |
| Nov 10 | Morning 2 | Hebrews 3 v. 7 to 4 v. 14 | Hebrews 3:17-4:14 |
| Dec 21 | Morning 2 | John 20 v. 19 to v. 24 | John 19:1-24 |
| Dec 27 | Morning 2 | John 13 v. 23 to v. 36 | John 23:1-36 |

Source 2 also links some cells to the wrong book (for example Ezekiel for Jeremiah on August
11 to 23), and the spagosx files carry those links, plus garbled cells such as
`Acts+21:17:1-37`.
