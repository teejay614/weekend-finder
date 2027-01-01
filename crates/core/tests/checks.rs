//! Plan 1, Task 3 (Issue #14): staging checks. PRD-001 FR-3, NFR-2, NFR-3.
//!
//! Every test runs at the same clock, Thu Jan 7, 2027 at 9:00 AM Eastern
//! (14:00 UTC), and starts from one clean row: "Family Bison Hike" at Battelle
//! Darby Creek, Sat Jan 9 from 10:00 AM to noon Eastern, Free with no price,
//! all ages, from source `rec-parks` with terms ok. Each test changes only what
//! its criterion names.

use chrono::{DateTime, TimeZone, Utc};
use url::Url;
use weekend_core::checks::check;
use weekend_core::types::{
    AgeRule, IndoorOutdoor, PriceStatus, Rejection, Source, StagingEvent, TermsStatus,
};

/// A moment given in Eastern Standard Time (UTC-5, which holds all of January).
fn eastern(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap() + chrono::Duration::hours(5)
}

fn now() -> DateTime<Utc> {
    eastern(2027, 1, 7, 9, 0)
}

fn source(terms_status: TermsStatus) -> Source {
    Source {
        id: "rec-parks".into(),
        name: "Columbus Rec and Parks".into(),
        base_url: Url::parse("https://www.columbus.gov/recreation-and-parks").unwrap(),
        terms_status,
        attribution_text: "Listing from Columbus Rec and Parks".into(),
    }
}

fn clean_row() -> StagingEvent {
    StagingEvent {
        source_id: "rec-parks".into(),
        source_event_id: "4417".into(),
        source_url: Some("https://www.columbus.gov/events/family-bison-hike".into()),
        ticket_url: None,
        title: Some("Family Bison Hike".into()),
        starts_at: Some(eastern(2027, 1, 9, 10, 0)),
        ends_at: Some(eastern(2027, 1, 9, 12, 0)),
        all_day: false,
        venue_name: Some("Battelle Darby Creek".into()),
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

fn run(row: &StagingEvent) -> Result<(), Vec<Rejection>> {
    check(row, &source(TermsStatus::Ok), now())
}

// AC-1
#[test]
fn clean_columbus_row_passes() {
    assert_eq!(run(&clean_row()), Ok(()));
}

// AC-2
#[test]
fn missing_title_is_rejected() {
    let mut row = clean_row();
    row.title = None;
    assert_eq!(run(&row), Err(vec![Rejection::MissingField("title")]));
}

// AC-2
#[test]
fn blank_title_counts_as_missing() {
    let mut row = clean_row();
    row.title = Some("   ".into());
    assert_eq!(run(&row), Err(vec![Rejection::MissingField("title")]));
}

// AC-3
#[test]
fn missing_start_is_rejected() {
    let mut row = clean_row();
    row.starts_at = None;
    assert_eq!(run(&row), Err(vec![Rejection::MissingField("starts_at")]));
}

// AC-3
#[test]
fn missing_source_link_is_rejected() {
    let mut row = clean_row();
    row.source_url = None;
    assert_eq!(run(&row), Err(vec![Rejection::MissingField("source_url")]));
}

// AC-3
#[test]
fn blank_source_link_counts_as_missing() {
    let mut row = clean_row();
    row.source_url = Some(String::new());
    assert_eq!(run(&row), Err(vec![Rejection::MissingField("source_url")]));
}

// AC-3
#[test]
fn missing_venue_name_is_rejected() {
    let mut row = clean_row();
    row.venue_name = None;
    assert_eq!(run(&row), Err(vec![Rejection::MissingField("venue_name")]));
}

// AC-3
#[test]
fn blank_venue_name_counts_as_missing() {
    let mut row = clean_row();
    row.venue_name = Some(" ".into());
    assert_eq!(run(&row), Err(vec![Rejection::MissingField("venue_name")]));
}

// AC-4
#[test]
fn missing_latitude_is_a_missing_location_not_outside_the_area() {
    let mut row = clean_row();
    row.lat = None;
    assert_eq!(run(&row), Err(vec![Rejection::MissingField("location")]));
}

// AC-4
#[test]
fn missing_longitude_is_a_missing_location_not_outside_the_area() {
    let mut row = clean_row();
    row.lng = None;
    assert_eq!(run(&row), Err(vec![Rejection::MissingField("location")]));
}

// AC-5
#[test]
fn source_that_needs_permission_is_not_allowed() {
    let result = check(&clean_row(), &source(TermsStatus::NeedsPermission), now());
    assert_eq!(result, Err(vec![Rejection::SourceNotAllowed]));
}

// AC-5
#[test]
fn source_that_is_off_is_not_allowed() {
    let result = check(&clean_row(), &source(TermsStatus::Off), now());
    assert_eq!(result, Err(vec![Rejection::SourceNotAllowed]));
}

// AC-6
#[test]
fn ending_a_minute_before_the_start_is_rejected() {
    let mut row = clean_row();
    row.ends_at = Some(eastern(2027, 1, 9, 9, 59));
    assert_eq!(run(&row), Err(vec![Rejection::EndsBeforeStart]));
}

// AC-6
#[test]
fn ending_at_the_start_time_is_rejected() {
    let mut row = clean_row();
    row.ends_at = row.starts_at;
    assert_eq!(run(&row), Err(vec![Rejection::EndsBeforeStart]));
}

// AC-7
#[test]
fn event_that_ended_yesterday_is_already_over() {
    let mut row = clean_row();
    row.starts_at = Some(eastern(2027, 1, 6, 18, 0));
    row.ends_at = Some(eastern(2027, 1, 6, 20, 0));
    assert_eq!(run(&row), Err(vec![Rejection::AlreadyOver]));
}

// AC-7
#[test]
fn event_ending_right_now_is_already_over() {
    let mut row = clean_row();
    row.starts_at = Some(eastern(2027, 1, 7, 7, 0));
    row.ends_at = Some(now());
    assert_eq!(run(&row), Err(vec![Rejection::AlreadyOver]));
}

// AC-8
#[test]
fn multi_day_festival_still_on_passes() {
    let mut row = clean_row();
    row.starts_at = Some(eastern(2027, 1, 6, 10, 0));
    row.ends_at = Some(eastern(2027, 1, 8, 17, 0));
    assert_eq!(run(&row), Ok(()));
}

// AC-9
#[test]
fn no_end_time_and_start_passed_is_already_over() {
    let mut row = clean_row();
    row.starts_at = Some(eastern(2027, 1, 6, 19, 0));
    row.ends_at = None;
    assert_eq!(run(&row), Err(vec![Rejection::AlreadyOver]));
}

// AC-9
#[test]
fn no_end_time_and_start_ahead_passes() {
    let mut row = clean_row();
    row.ends_at = None;
    assert_eq!(run(&row), Ok(()));
}

// AC-10
#[test]
fn low_price_above_high_price_is_rejected() {
    let mut row = clean_row();
    row.price_status = PriceStatus::Paid;
    row.price_min_cents = Some(2500);
    row.price_max_cents = Some(1000);
    assert_eq!(run(&row), Err(vec![Rejection::PriceRangeInverted]));
}

// AC-10
#[test]
fn equal_low_and_high_prices_pass() {
    let mut row = clean_row();
    row.price_status = PriceStatus::Paid;
    row.price_min_cents = Some(2500);
    row.price_max_cents = Some(2500);
    assert_eq!(run(&row), Ok(()));
}

// AC-11
#[test]
fn negative_low_price_is_rejected() {
    let mut row = clean_row();
    row.price_status = PriceStatus::Paid;
    row.price_min_cents = Some(-1000);
    assert_eq!(run(&row), Err(vec![Rejection::NegativePrice]));
}

// AC-11
#[test]
fn negative_high_price_is_rejected() {
    let mut row = clean_row();
    row.price_status = PriceStatus::Paid;
    row.price_max_cents = Some(-1000);
    assert_eq!(run(&row), Err(vec![Rejection::NegativePrice]));
}

// AC-12
#[test]
fn free_with_a_low_price_is_rejected() {
    let mut row = clean_row();
    row.price_min_cents = Some(2500);
    assert_eq!(run(&row), Err(vec![Rejection::FreeWithPrice]));
}

// AC-12
#[test]
fn free_with_a_high_price_is_rejected() {
    let mut row = clean_row();
    row.price_max_cents = Some(2500);
    assert_eq!(run(&row), Err(vec![Rejection::FreeWithPrice]));
}

// AC-12
#[test]
fn free_at_zero_dollars_passes() {
    let mut row = clean_row();
    row.price_min_cents = Some(0);
    row.price_max_cents = Some(0);
    assert_eq!(run(&row), Ok(()));
}

// AC-13
#[test]
fn unknown_price_with_no_amounts_passes_and_stays_unknown() {
    let mut row = clean_row();
    row.price_status = PriceStatus::Unknown;
    assert_eq!(run(&row), Ok(()));
    assert_eq!(row.price_status, PriceStatus::Unknown);
    assert_eq!(row.price_min_cents, None);
    assert_eq!(row.price_max_cents, None);
}

// AC-14
#[test]
fn adults_only_event_with_family_tag_is_rejected() {
    let mut row = clean_row();
    row.age_rule = AgeRule::Adults21;
    row.tags = vec!["family".into()];
    assert_eq!(run(&row), Err(vec![Rejection::AdultsWithFamilyTag]));
}

// AC-14
#[test]
fn adults_only_event_with_kids_tag_in_any_case_is_rejected() {
    let mut row = clean_row();
    row.age_rule = AgeRule::Adults21;
    row.tags = vec!["outdoors".into(), "Kids".into()];
    assert_eq!(run(&row), Err(vec![Rejection::AdultsWithFamilyTag]));
}

// AC-14
#[test]
fn adults_only_event_without_family_tags_passes() {
    let mut row = clean_row();
    row.age_rule = AgeRule::Adults21;
    row.tags = vec!["music".into()];
    assert_eq!(run(&row), Ok(()));
}

// AC-15
#[test]
fn http_source_link_is_rejected() {
    let mut row = clean_row();
    row.source_url = Some("http://www.columbus.gov/events/family-bison-hike".into());
    assert_eq!(run(&row), Err(vec![Rejection::NotHttps("source_url")]));
}

// AC-15
#[test]
fn source_link_that_is_not_a_link_is_rejected() {
    let mut row = clean_row();
    row.source_url = Some("family bison hike".into());
    assert_eq!(run(&row), Err(vec![Rejection::NotHttps("source_url")]));
}

// AC-15
#[test]
fn http_ticket_link_is_rejected() {
    let mut row = clean_row();
    row.ticket_url = Some("http://tickets.example.com/bison-hike".into());
    assert_eq!(run(&row), Err(vec![Rejection::NotHttps("ticket_url")]));
}

// AC-15
#[test]
fn https_ticket_link_passes() {
    let mut row = clean_row();
    row.ticket_url = Some("https://tickets.example.com/bison-hike".into());
    assert_eq!(run(&row), Ok(()));
}

// AC-16
#[test]
fn venue_in_cleveland_is_outside_the_area() {
    let mut row = clean_row();
    row.lat = Some(41.5);
    row.lng = Some(-81.7);
    assert_eq!(run(&row), Err(vec![Rejection::OutsideArea]));
}

// AC-16
#[test]
fn venue_on_the_north_east_corner_of_the_area_passes() {
    let mut row = clean_row();
    row.lat = Some(40.7);
    row.lng = Some(-82.3);
    assert_eq!(run(&row), Ok(()));
}

// AC-16
#[test]
fn venue_on_the_south_west_corner_of_the_area_passes() {
    let mut row = clean_row();
    row.lat = Some(39.5);
    row.lng = Some(-83.7);
    assert_eq!(run(&row), Ok(()));
}

// AC-17
#[test]
fn every_failure_is_reported_in_rule_order() {
    let mut row = clean_row();
    row.title = None;
    row.source_url = Some("http://www.columbus.gov/events/family-bison-hike".into());
    row.lat = Some(41.5);
    row.lng = Some(-81.7);
    assert_eq!(
        run(&row),
        Err(vec![
            Rejection::MissingField("title"),
            Rejection::NotHttps("source_url"),
            Rejection::OutsideArea,
        ])
    );
}

// AC-16 (QA round 1, gap 1)
#[test]
fn venue_with_longitude_outside_the_area_is_rejected() {
    let mut row = clean_row();
    row.lat = Some(39.76);
    row.lng = Some(-84.19); // Dayton
    assert_eq!(run(&row), Err(vec![Rejection::OutsideArea]));
}

// AC-16 (QA round 1, gap 1)
#[test]
fn venue_with_latitude_outside_the_area_is_rejected() {
    let mut row = clean_row();
    row.lat = Some(41.0);
    row.lng = Some(-83.00);
    assert_eq!(run(&row), Err(vec![Rejection::OutsideArea]));
}

// AC-17 (QA round 1, gap 2)
#[test]
fn a_row_failing_every_rule_reports_them_in_rule_order() {
    let mut row = clean_row();
    row.venue_name = None;
    row.ends_at = Some(eastern(2027, 1, 9, 9, 59));
    row.price_status = PriceStatus::Paid;
    row.price_min_cents = Some(2500);
    row.price_max_cents = Some(1000);
    row.age_rule = AgeRule::Adults21;
    row.tags = vec!["family".into()];
    row.ticket_url = Some("http://tickets.example.com/bison-hike".into());
    row.lat = Some(39.76);
    row.lng = Some(-84.19);
    assert_eq!(
        check(&row, &source(TermsStatus::Off), now()),
        Err(vec![
            Rejection::MissingField("venue_name"),
            Rejection::SourceNotAllowed,
            Rejection::EndsBeforeStart,
            Rejection::PriceRangeInverted,
            Rejection::AdultsWithFamilyTag,
            Rejection::NotHttps("ticket_url"),
            Rejection::OutsideArea,
        ])
    );
}

// AC-15 (QA round 1, gap 3)
#[test]
fn source_link_missing_the_colon_is_rejected() {
    let mut row = clean_row();
    row.source_url = Some("https//www.columbus.gov/events/family-bison-hike".into());
    assert_eq!(run(&row), Err(vec![Rejection::NotHttps("source_url")]));
}

// AC-15 (QA round 1, gap 3): a blank ticket link is no ticket link, the
// same way a blank title or source link counts as missing.
#[test]
fn blank_ticket_link_counts_as_no_ticket_link() {
    let mut row = clean_row();
    row.ticket_url = Some("  ".into());
    assert_eq!(run(&row), Ok(()));
}

// AC-17 (QA round 2, optional gap): order within the price rule.
#[test]
fn two_price_faults_come_back_in_rule_order() {
    let mut row = clean_row();
    row.price_status = PriceStatus::Paid;
    row.price_min_cents = Some(-1000);
    row.price_max_cents = Some(-2000);
    assert_eq!(
        run(&row),
        Err(vec![
            Rejection::PriceRangeInverted,
            Rejection::NegativePrice
        ])
    );
}
