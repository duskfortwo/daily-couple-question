//! One reflective question per calendar day for two people.
//!
//! [`question_for_date`] needs nothing but a date, so both partners get the same
//! question without exchanging any data. The deck in [`QUESTIONS`] is shuffled
//! once and then walked a day at a time: nothing repeats until every question
//! has had its turn. [`days_together`] counts the days since a start date.
//!
//! ```
//! use daily_couple_question::{days_together, question_for_date, CalendarDate};
//!
//! let today: CalendarDate = "2026-12-25".parse()?;
//! let question = question_for_date(today);
//! assert_eq!(question.id, "tender-04");
//! assert_eq!(question.text, "What is a fear you have outgrown, and how did it leave?");
//!
//! let start = CalendarDate::new(2024, 2, 14)?;
//! assert_eq!(days_together(start, today)?, 1045);
//! # Ok::<(), daily_couple_question::DateError>(())
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::fmt;
use std::str::FromStr;

mod questions;

pub use questions::QUESTIONS;

/// The seed [`question_for_date`] uses.
pub const DEFAULT_SEED: &str = "dusk";

/// What a question is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[allow(missing_docs)]
pub enum Theme {
    Today,
    Us,
    Memory,
    Home,
    Gratitude,
    Rest,
    Closeness,
    Tender,
    Growth,
    Family,
    Future,
    Wonder,
}

impl Theme {
    /// The lowercase name, for example `"tender"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::Us => "us",
            Self::Memory => "memory",
            Self::Home => "home",
            Self::Gratitude => "gratitude",
            Self::Rest => "rest",
            Self::Closeness => "closeness",
            Self::Tender => "tender",
            Self::Growth => "growth",
            Self::Family => "family",
            Self::Future => "future",
            Self::Wonder => "wonder",
        }
    }
}

impl fmt::Display for Theme {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.pad(self.as_str())
    }
}

/// One reflective, open question for a quiet evening.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Question {
    /// Stable identifier, for example `"memory-04"`.
    pub id: &'static str,
    /// The group the question belongs to.
    pub theme: Theme,
    /// The question itself.
    pub text: &'static str,
}

/// A day on the calendar, in the years 0 to 9999. It has no time and no time zone.
///
/// Parse one from `YYYY-MM-DD` or build it from numbers:
///
/// ```
/// use daily_couple_question::CalendarDate;
///
/// let date = CalendarDate::new(2026, 3, 8)?;
/// assert_eq!(date, "2026-03-08".parse()?);
/// assert_eq!(date.to_string(), "2026-03-08");
/// assert!(CalendarDate::new(2026, 2, 30).is_err());
/// # Ok::<(), daily_couple_question::DateError>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CalendarDate {
    // Field order matters: the derived ordering is chronological.
    year: u16,
    month: u8,
    day: u8,
}

impl CalendarDate {
    /// Creates a date; `month` and `day` count from 1.
    ///
    /// # Errors
    ///
    /// [`DateError::Invalid`] if there is no such day.
    pub fn new(year: u16, month: u8, day: u8) -> Result<Self, DateError> {
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let days_in_month = match month {
            4 | 6 | 9 | 11 => 30,
            2 if leap => 29,
            2 => 28,
            _ => 31,
        };
        if year > 9999 || !(1..=12).contains(&month) || day < 1 || day > days_in_month {
            return Err(DateError::Invalid(format!("{year:04}-{month:02}-{day:02}")));
        }
        Ok(Self { year, month, day })
    }

    /// Whole days since 1970-01-01, negative before it.
    fn day_number(self) -> i32 {
        // Count from March, so that a leap day is the last day of its year.
        let month = i32::from(self.month);
        let (year, months_since_march) = if month > 2 {
            (i32::from(self.year), month - 3)
        } else {
            (i32::from(self.year) - 1, month + 9)
        };
        let leap_days = year.div_euclid(4) - year.div_euclid(100) + year.div_euclid(400);
        let day_of_year = (153 * months_since_march + 2) / 5 + i32::from(self.day) - 1;
        year * 365 + leap_days + day_of_year - 719_468
    }
}

impl FromStr for CalendarDate {
    type Err = DateError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let well_formed = s.len() == 10
            && s.bytes().enumerate().all(|(i, b)| match i {
                4 | 7 => b == b'-',
                _ => b.is_ascii_digit(),
            });
        if !well_formed {
            return Err(DateError::Invalid(s.to_string()));
        }
        let number = |digits: &str| digits.bytes().fold(0, |n, b| n * 10 + u16::from(b - b'0'));
        Self::new(
            number(&s[..4]),
            number(&s[5..7]) as u8,
            number(&s[8..]) as u8,
        )
    }
}

impl fmt::Display for CalendarDate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

/// A problem with a date.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DateError {
    /// Not a real calendar date, or not written as `YYYY-MM-DD`.
    Invalid(String),
    /// The start date given to [`days_together`] is later than today.
    StartAfterToday {
        /// The start date.
        start: CalendarDate,
        /// The day it was compared with.
        today: CalendarDate,
    },
}

impl fmt::Display for DateError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(date) => {
                write!(f, "expected a real date as YYYY-MM-DD, got {date:?}")
            }
            Self::StartAfterToday { start, today } => {
                write!(f, "start date {start} is after {today}")
            }
        }
    }
}

impl std::error::Error for DateError {}

/// The question for a date, in the order everyone shares.
///
/// The same date always gives the same question, and any run of
/// `QUESTIONS.len()` days has no repeats.
///
/// ```
/// use daily_couple_question::{question_for_date, CalendarDate};
///
/// let date = CalendarDate::new(2026, 12, 25)?;
/// assert_eq!(question_for_date(date), question_for_date(date));
/// # Ok::<(), daily_couple_question::DateError>(())
/// ```
pub fn question_for_date(date: CalendarDate) -> &'static Question {
    question_for_date_with_seed(date, DEFAULT_SEED)
}

/// The question for a date, in an order of the deck that belongs to `seed`.
///
/// Both partners must use exactly the same seed.
///
/// ```
/// use daily_couple_question::{question_for_date, question_for_date_with_seed, CalendarDate};
///
/// let date = CalendarDate::new(2026, 12, 25)?;
/// let ours = question_for_date_with_seed(date, "ana+sam");
/// assert_ne!(ours, question_for_date(date));
/// # Ok::<(), daily_couple_question::DateError>(())
/// ```
pub fn question_for_date_with_seed(date: CalendarDate, seed: &str) -> &'static Question {
    let deck = shuffled_deck(seed);
    deck[date.day_number().rem_euclid(deck.len() as i32) as usize]
}

/// Calendar days from `start` to `today`: 0 on the start date, 1 the day after.
///
/// # Errors
///
/// [`DateError::StartAfterToday`] if `start` is later than `today`.
///
/// ```
/// use daily_couple_question::{days_together, CalendarDate};
///
/// let start = CalendarDate::new(2025, 12, 31)?;
/// assert_eq!(days_together(start, start)?, 0);
/// assert_eq!(days_together(start, CalendarDate::new(2026, 1, 1)?)?, 1);
/// # Ok::<(), daily_couple_question::DateError>(())
/// ```
pub fn days_together(start: CalendarDate, today: CalendarDate) -> Result<u32, DateError> {
    u32::try_from(today.day_number() - start.day_number())
        .map_err(|_| DateError::StartAfterToday { start, today })
}

/// Fisher-Yates shuffle driven by a small seeded generator (FNV-1a hash into mulberry32).
///
/// The npm package runs the same steps. Changing any of them changes the published schedule.
fn shuffled_deck(seed: &str) -> Vec<&'static Question> {
    // JavaScript strings are UTF-16, so the hash runs over UTF-16 units.
    let mut state = seed.encode_utf16().fold(0x811c_9dc5_u32, |hash, unit| {
        (hash ^ u32::from(unit)).wrapping_mul(0x0100_0193)
    });
    let mut deck: Vec<&'static Question> = QUESTIONS.iter().collect();
    for i in (1..deck.len()).rev() {
        state = state.wrapping_add(0x6d2b_79f5);
        let mut t = (state ^ (state >> 15)).wrapping_mul(state | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        let random = t ^ (t >> 14);
        // Scale the 32-bit number to 0..=i.
        let j = (u64::from(random) * (i as u64 + 1)) >> 32;
        deck.swap(i, j as usize);
    }
    deck
}

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeExamples;
