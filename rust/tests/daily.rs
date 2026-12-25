use std::collections::HashSet;

use daily_couple_question::{
    days_together, question_for_date, question_for_date_with_seed, CalendarDate, DateError,
    QUESTIONS,
};

fn date(s: &str) -> CalendarDate {
    s.parse().unwrap()
}

/// Rows of (date, seed, question id) recorded from the npm library.
fn schedule() -> Vec<(CalendarDate, &'static str, &'static str)> {
    include_str!("fixtures/schedule.tsv")
        .lines()
        .map(|line| {
            let fields: Vec<&str> = line.split('\t').collect();
            (date(fields[0]), fields[1], fields[2])
        })
        .collect()
}

#[test]
fn deck_has_180_unique_questions() {
    assert_eq!(QUESTIONS.len(), 180);
    let ids: HashSet<_> = QUESTIONS.iter().map(|q| q.id).collect();
    let texts: HashSet<_> = QUESTIONS.iter().map(|q| q.text.to_lowercase()).collect();
    assert_eq!((ids.len(), texts.len()), (180, 180));
}

#[test]
fn keeps_the_published_schedule_stable() {
    assert_eq!(question_for_date(date("2026-12-25")).id, "tender-04");
}

#[test]
fn does_not_repeat_within_a_full_deck() {
    // The recorded schedule starts with three runs of 181 consecutive days.
    for run in schedule()[..543].chunks(181) {
        let ids: Vec<_> = run.iter().map(|r| question_for_date(r.0).id).collect();
        assert_eq!(ids[..180].iter().collect::<HashSet<_>>().len(), 180);
        assert_eq!(ids[180], ids[0]);
    }
}

#[test]
fn a_seed_gives_another_order_without_repeats() {
    let days: Vec<_> = schedule()[..180].iter().map(|r| r.0).collect();
    let ours: Vec<_> = days
        .iter()
        .map(|d| question_for_date_with_seed(*d, "ana+sam").id)
        .collect();
    let shared: Vec<_> = days.iter().map(|d| question_for_date(*d).id).collect();
    assert_eq!(ours.iter().collect::<HashSet<_>>().len(), 180);
    assert_ne!(ours, shared);
}

#[test]
fn rejects_dates_that_are_not_on_the_calendar() {
    for bad in [
        "2026-02-30",
        "2026-02-29",
        "2100-02-29",
        "2026-13-01",
        "2026-00-01",
        "2026-01-00",
        "2026-1-5",
        "+026-01-05",
        "2026-12-25T10:00:00Z",
        "today",
        "",
    ] {
        assert_eq!(
            bad.parse::<CalendarDate>(),
            Err(DateError::Invalid(bad.into()))
        );
    }
    assert!(CalendarDate::new(10_000, 1, 1).is_err());
    assert!(CalendarDate::new(2026, 4, 31).is_err());
}

#[test]
fn dates_print_and_sort_by_calendar() {
    assert_eq!(
        CalendarDate::new(50, 1, 1).unwrap().to_string(),
        "0050-01-01"
    );
    assert!(date("2026-09-30") < date("2026-10-01"));
    assert!(date("2025-12-31") < date("2026-01-01"));
}

#[test]
fn counts_days_from_zero() {
    let days = |a, b| days_together(date(a), date(b)).unwrap();
    assert_eq!(days("2026-12-25", "2026-12-25"), 0);
    assert_eq!(days("2026-12-24", "2026-12-25"), 1);
    assert_eq!(days("2024-02-28", "2024-03-01"), 2);
    assert_eq!(days("2025-12-25", "2026-12-25"), 365);
}

#[test]
fn rejects_a_start_date_in_the_future() {
    let (start, today) = (date("2026-12-26"), date("2026-12-25"));
    let err = days_together(start, today).unwrap_err();
    assert_eq!(err, DateError::StartAfterToday { start, today });
    assert_eq!(err.to_string(), "start date 2026-12-26 is after 2026-12-25");
}

/// The remaining tests compare with the npm library (see fixtures/generate.mjs).
#[test]
fn deck_matches_the_npm_library() {
    let ours: String = QUESTIONS
        .iter()
        .map(|q| format!("{}\t{}\t{}\n", q.id, q.theme, q.text))
        .collect();
    assert_eq!(ours, include_str!("fixtures/questions.tsv"));
}

#[test]
fn schedule_matches_the_npm_library() {
    let rows = schedule();
    assert_eq!(rows.len(), 591);
    for (day, seed, id) in rows {
        let question = question_for_date_with_seed(day, seed);
        assert_eq!(question.id, id, "{day} {seed:?}");
    }
}

#[test]
fn day_counts_match_the_npm_library() {
    let mut cases = 0;
    for line in include_str!("fixtures/days.tsv").lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let days = days_together(date(fields[0]), date(fields[1])).unwrap();
        assert_eq!(days.to_string(), fields[2], "{line}");
        cases += 1;
    }
    assert_eq!(cases, 76);
}
