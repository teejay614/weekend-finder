//! Plan 1, Task 4 (Issue #16): duplicate matching. PRD-001 FR-4, NFR-6.
//!
//! Every test starts from one base pair. Row A is "Family Bison Hike" at
//! Battelle Darby Creek, starting Sat Jan 9, 2027 at 10:00 AM Eastern, from
//! `rec-parks`. Row B is "family bison hike!" at the same venue, from
//! `metro-parks`. Each test changes only what its criterion names.

use chrono::{DateTime, TimeZone, Utc};
use weekend_core::dedupe::same_event;
use weekend_core::types::{AgeRule, IndoorOutdoor, PriceStatus, StagingEvent};

/// A moment given in Eastern Standard Time (UTC-5, which holds all of January).
fn eastern(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap() + chrono::Duration::hours(5)
}

fn row(
    source_id: &str,
    event_id: &str,
    title: &str,
    venue: &str,
    starts: DateTime<Utc>,
) -> StagingEvent {
    StagingEvent {
        source_id: source_id.into(),
        source_event_id: event_id.into(),
        source_url: Some(format!("https://example.org/{source_id}/{event_id}")),
        ticket_url: None,
        title: Some(title.into()),
        starts_at: Some(starts),
        ends_at: Some(starts + chrono::Duration::hours(2)),
        all_day: false,
        venue_name: Some(venue.into()),
        lat: Some(39.96),
        lng: Some(-83.00),
        price_min_cents: None,
        price_max_cents: None,
        price_status: PriceStatus::Free,
        age_rule: AgeRule::AllAges,
        tags: vec!["outdoors".into()],
        indoor_outdoor: IndoorOutdoor::Outdoor,
    }
}

fn row_a() -> StagingEvent {
    row(
        "rec-parks",
        "4417",
        "Family Bison Hike",
        "Battelle Darby Creek",
        eastern(2027, 1, 9, 10, 0),
    )
}

/// Row B at the given Eastern time on Sat Jan 9.
fn row_b_at(h: u32, mi: u32) -> StagingEvent {
    row(
        "metro-parks",
        "mp-981",
        "family bison hike!",
        "Battelle Darby Creek",
        eastern(2027, 1, 9, h, mi),
    )
}

// AC-1
#[test]
fn rows_fifteen_minutes_apart_are_the_same_event() {
    assert!(same_event(&row_a(), &row_b_at(10, 15)));
}

// AC-2
#[test]
fn rows_forty_five_minutes_apart_are_not_the_same_event() {
    assert!(!same_event(&row_a(), &row_b_at(10, 45)));
}

// AC-3
#[test]
fn exactly_thirty_minutes_apart_is_the_same_event() {
    assert!(same_event(&row_a(), &row_b_at(10, 30)));
}

// AC-3
#[test]
fn thirty_one_minutes_apart_is_not_the_same_event() {
    assert!(!same_event(&row_a(), &row_b_at(10, 31)));
}

// AC-4
#[test]
fn a_row_starting_fifteen_minutes_earlier_is_the_same_event() {
    assert!(same_event(&row_a(), &row_b_at(9, 45)));
}

// AC-5
#[test]
fn the_same_title_at_another_venue_is_not_the_same_event() {
    let mut b = row_b_at(10, 0);
    b.venue_name = Some("Highbanks Metro Park".into());
    assert!(!same_event(&row_a(), &b));
}

// AC-6
#[test]
fn venue_names_differing_only_in_case_and_punctuation_match() {
    let mut b = row_b_at(10, 0);
    b.venue_name = Some("battelle darby creek.".into());
    assert!(same_event(&row_a(), &b));
}

fn music_hall_pair() -> (StagingEvent, StagingEvent) {
    let eight_pm = eastern(2027, 1, 9, 20, 0);
    (
        row(
            "rec-parks",
            "5001",
            "Jazz Night",
            "Short North Music Hall",
            eight_pm,
        ),
        row(
            "metro-parks",
            "mp-5002",
            "Trivia Night",
            "Short North Music Hall",
            eight_pm,
        ),
    )
}

// AC-7
#[test]
fn different_shows_at_one_venue_and_time_are_not_the_same_event() {
    let (jazz, trivia) = music_hall_pair();
    assert!(!same_event(&jazz, &trivia));
}

// AC-8
#[test]
fn a_nearly_identical_title_is_the_same_event() {
    let mut b = row_b_at(10, 0);
    b.title = Some("Family Bison Hikes".into());
    assert!(same_event(&row_a(), &b));
}

// AC-9
#[test]
fn a_title_sharing_most_words_but_naming_another_animal_is_not_the_same_event() {
    let mut b = row_b_at(10, 0);
    b.title = Some("Family Owl Hike".into());
    assert!(!same_event(&row_a(), &b));
}

// AC-10
#[test]
fn curly_and_straight_apostrophes_and_extra_spaces_match() {
    let mut a = row_a();
    a.title = Some("Kids\u{2019} Winter Fest".into());
    let mut b = row_b_at(10, 0);
    b.title = Some("Kids' Winter  Fest ".into());
    assert!(same_event(&a, &b));
}

// AC-11
#[test]
fn titles_of_only_punctuation_never_match() {
    let mut a = row_a();
    a.title = Some("!!!".into());
    let mut b = row_b_at(10, 0);
    b.title = Some("!!!".into());
    assert!(!same_event(&a, &b));
}

// AC-12
#[test]
fn a_row_with_no_title_never_matches() {
    let mut b = row_b_at(10, 0);
    b.title = None;
    assert!(!same_event(&row_a(), &b));
    assert!(!same_event(&b, &row_a()));
}

// AC-12
#[test]
fn a_row_with_no_start_never_matches() {
    let mut b = row_b_at(10, 0);
    b.starts_at = None;
    assert!(!same_event(&row_a(), &b));
    assert!(!same_event(&b, &row_a()));
}

// AC-12
#[test]
fn a_row_with_no_venue_name_never_matches() {
    let mut b = row_b_at(10, 0);
    b.venue_name = None;
    assert!(!same_event(&row_a(), &b));
    assert!(!same_event(&b, &row_a()));
}

// AC-13
#[test]
fn two_rows_from_one_source_can_be_the_same_event() {
    let mut b = row_b_at(10, 15);
    b.source_id = "rec-parks".into();
    b.source_event_id = "4418".into();
    assert!(same_event(&row_a(), &b));
}

// AC-14
#[test]
fn two_date_only_rows_for_the_same_day_are_the_same_event() {
    // A date-only Jan 9 event starts at midnight Eastern, 05:00Z.
    let midnight = eastern(2027, 1, 9, 0, 0);
    let mut a = row_a();
    let mut b = row_b_at(0, 0);
    for r in [&mut a, &mut b] {
        r.starts_at = Some(midnight);
        r.ends_at = Some(midnight + chrono::Duration::hours(24) - chrono::Duration::minutes(1));
        r.all_day = true;
    }
    assert_eq!(
        a.starts_at,
        Some(Utc.with_ymd_and_hms(2027, 1, 9, 5, 0, 0).unwrap())
    );
    assert!(same_event(&a, &b));
}

// AC-15
#[test]
fn the_answer_is_the_same_whichever_row_comes_first() {
    let mut other_venue = row_b_at(10, 0);
    other_venue.venue_name = Some("Highbanks Metro Park".into());
    let (jazz, trivia) = music_hall_pair();
    let pairs = [
        (row_a(), row_b_at(10, 15)), // AC-1
        (row_a(), row_b_at(10, 45)), // AC-2
        (row_a(), other_venue),      // AC-5
        (jazz, trivia),              // AC-7
    ];
    for (a, b) in &pairs {
        assert_eq!(
            same_event(a, b),
            same_event(b, a),
            "{:?} vs {:?}",
            a.title,
            b.title
        );
    }
}

// QA round 1, gap 1 (AC-10): venues must match exactly, so this is where the
// cleanup of spaces is proven.
#[test]
fn venue_names_with_extra_spaces_match() {
    let mut b = row_b_at(10, 0);
    b.venue_name = Some("  Battelle   Darby Creek ".into());
    assert!(same_event(&row_a(), &b));
}

// QA round 1, gap 1 (AC-10): a curly apostrophe is punctuation too.
#[test]
fn venue_names_with_curly_and_straight_apostrophes_match() {
    let mut a = row_a();
    a.venue_name = Some("Rosie's Pub".into());
    let mut b = row_b_at(10, 0);
    b.venue_name = Some("Rosie\u{2019}s Pub".into());
    assert!(same_event(&a, &b));
}

// QA round 1, gap 2 (AC-12, "and the same for A")
#[test]
fn two_rows_both_missing_a_venue_name_never_match() {
    let mut a = row_a();
    a.venue_name = None;
    let mut b = row_b_at(10, 0);
    b.venue_name = None;
    assert!(!same_event(&a, &b));
}

// QA round 1, gap 2 (AC-12, "and the same for A")
#[test]
fn two_rows_both_missing_a_title_never_match() {
    let mut a = row_a();
    a.title = None;
    let mut b = row_b_at(10, 0);
    b.title = None;
    assert!(!same_event(&a, &b));
}

// QA round 1, gap 3 (AC-15 and the Product call on venues)
#[test]
fn a_longer_venue_name_is_not_the_same_venue_either_way_round() {
    let mut b = row_b_at(10, 0);
    b.venue_name = Some("Battelle Darby Creek Metro Park".into());
    assert!(!same_event(&row_a(), &b));
    assert!(!same_event(&b, &row_a()));
}

// QA round 1, gap 4 (AC-3): the gap is measured exactly, not in whole minutes.
#[test]
fn thirty_minutes_and_thirty_seconds_apart_is_not_the_same_event() {
    let mut b = row_b_at(10, 30);
    b.starts_at = b.starts_at.map(|t| t + chrono::Duration::seconds(30));
    assert!(!same_event(&row_a(), &b));
}

// QA round 1, gap 5 (the 0.92 rule): "Jazz Nite" scores about 0.94 against
// "Jazz Night", so it matches at 0.92 and would not at 0.95.
#[test]
fn a_misspelled_title_just_above_the_threshold_matches() {
    let eight_pm = eastern(2027, 1, 9, 20, 0);
    let a = row(
        "rec-parks",
        "5001",
        "Jazz Night",
        "Short North Music Hall",
        eight_pm,
    );
    let b = row(
        "metro-parks",
        "mp-5003",
        "Jazz Nite",
        "Short North Music Hall",
        eight_pm,
    );
    assert!(same_event(&a, &b));
}

// QA round 1, gap 6 (CLAUDE.md: test the March clock change). On Sun Mar 14,
// 2027 clocks jump from 2:00 to 3:00 AM Eastern, so 1:50 AM EST (06:50Z) and
// 3:10 AM EDT (07:10Z) are 20 real minutes apart.
#[test]
fn starts_across_the_march_clock_change_are_compared_in_real_minutes() {
    let mut a = row_a();
    a.starts_at = Some(Utc.with_ymd_and_hms(2027, 3, 14, 6, 50, 0).unwrap());
    let mut b = row_b_at(10, 0);
    b.starts_at = Some(Utc.with_ymd_and_hms(2027, 3, 14, 7, 10, 0).unwrap());
    assert!(same_event(&a, &b));
}
