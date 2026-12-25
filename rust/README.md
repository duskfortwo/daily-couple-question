# daily-couple-question

Two phones, one question. This crate turns a calendar date into a question worth talking about at the end of the day. Because the date is the only input, two people who never sync anything still land on the same question.

Inside are 180 open questions in 12 themes, written for this project, and a counter for the days you have been together. It is plain Rust with no dependencies and no network access.

## Usage

```sh
cargo add daily-couple-question
```

```rust
use daily_couple_question::{
    days_together, question_for_date, question_for_date_with_seed, CalendarDate, DateError,
};

fn main() -> Result<(), DateError> {
    let tonight: CalendarDate = "2027-02-14".parse()?;

    let question = question_for_date(tonight);
    println!("[{}] {}", question.theme, question.text);

    // Prefer an order of your own? Agree on a seed.
    let private = question_for_date_with_seed(tonight, "our-first-flat");
    println!("{}", private.text);

    let met = CalendarDate::new(2025, 2, 14)?;
    println!("{} days together", days_together(met, tonight)?);
    assert_eq!(days_together(met, tonight)?, 730);
    Ok(())
}
```

## Details worth knowing

**You supply the date.** The Rust standard library has no local time zone, so there is no "today" shortcut. Take year, month and day from the clock or date crate you already use and pass them to `CalendarDate::new`. Couples living in different time zones should settle on whose date counts.

**The schedule is a loop.** It runs through all 180 questions before starting over in the same order. If a later version changes the deck, the schedule moves too, so keep both sides on one version.

**The counter starts at zero.** The first day is 0, the next is 1. A start date in the future is an error, as is any date that is not on the calendar.

**It agrees with JavaScript.** The [npm edition](https://www.npmjs.com/package/daily-couple-question) uses the same deck and the same shuffle. A web app built on it and a Rust program built on this crate show the same question for the same date and seed; recorded npm output is part of the tests. The npm edition also includes an MCP server, which this crate does not.

## License and origin

MIT licensed. The people behind this crate also make [Dusk](https://duskfortwo.com/), an app for couples.
