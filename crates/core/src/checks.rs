//! The staging checks (spec "Staging checks", PRD-001 FR-3). Duplicates are
//! Task 4, and link reachability waits for plan 4.

use chrono::{DateTime, Utc};
use url::Url;

use crate::types::{AgeRule, PriceStatus, Rejection, Source, StagingEvent, TermsStatus};

/// The Columbus area: Franklin County and the next ring of counties, edges
/// included. Issue #1 (pick a city) will make this a per-city setting.
const AREA_LAT: (f64, f64) = (39.5, 40.7);
const AREA_LNG: (f64, f64) = (-83.7, -82.3);

/// Tags that mark an event for children or families.
const FAMILY_TAGS: [&str; 2] = ["family", "kids"];

/// Checks one staging row and returns every failure, in the order of the
/// rules: required fields, source, times, price, age, links, place. The row is
/// only read, so a missing price stays Unknown.
pub fn check(
    row: &StagingEvent,
    source: &Source,
    now: DateTime<Utc>,
) -> Result<(), Vec<Rejection>> {
    let mut failures = Vec::new();

    required_fields(row, &mut failures);
    if source.terms_status != TermsStatus::Ok {
        failures.push(Rejection::SourceNotAllowed);
    }
    times(row, now, &mut failures);
    price(row, &mut failures);
    if row.age_rule == AgeRule::Adults21 && has_family_tag(&row.tags) {
        failures.push(Rejection::AdultsWithFamilyTag);
    }
    links(row, &mut failures);
    if let (Some(lat), Some(lng)) = (row.lat, row.lng)
        && !in_area(lat, lng)
    {
        failures.push(Rejection::OutsideArea);
    }

    if failures.is_empty() {
        Ok(())
    } else {
        Err(failures)
    }
}

fn blank(value: &Option<String>) -> bool {
    value.as_deref().is_none_or(|v| v.trim().is_empty())
}

fn required_fields(row: &StagingEvent, failures: &mut Vec<Rejection>) {
    if blank(&row.title) {
        failures.push(Rejection::MissingField("title"));
    }
    if row.starts_at.is_none() {
        failures.push(Rejection::MissingField("starts_at"));
    }
    if blank(&row.source_url) {
        failures.push(Rejection::MissingField("source_url"));
    }
    if blank(&row.venue_name) {
        failures.push(Rejection::MissingField("venue_name"));
    }
    if row.lat.is_none() || row.lng.is_none() {
        failures.push(Rejection::MissingField("location"));
    }
}

fn times(row: &StagingEvent, now: DateTime<Utc>, failures: &mut Vec<Rejection>) {
    if let (Some(start), Some(end)) = (row.starts_at, row.ends_at)
        && end <= start
    {
        failures.push(Rejection::EndsBeforeStart);
    }
    // With no end time, the start decides whether the event is over.
    if let Some(last) = row.ends_at.or(row.starts_at)
        && last <= now
    {
        failures.push(Rejection::AlreadyOver);
    }
}

fn price(row: &StagingEvent, failures: &mut Vec<Rejection>) {
    let (min, max) = (row.price_min_cents, row.price_max_cents);
    if let (Some(min), Some(max)) = (min, max)
        && min > max
    {
        failures.push(Rejection::PriceRangeInverted);
    }
    if min.is_some_and(|c| c < 0) || max.is_some_and(|c| c < 0) {
        failures.push(Rejection::NegativePrice);
    }
    if row.price_status == PriceStatus::Free
        && (min.is_some_and(|c| c > 0) || max.is_some_and(|c| c > 0))
    {
        failures.push(Rejection::FreeWithPrice);
    }
}

fn has_family_tag(tags: &[String]) -> bool {
    tags.iter().any(|tag| {
        FAMILY_TAGS
            .iter()
            .any(|f| tag.trim().eq_ignore_ascii_case(f))
    })
}

fn links(row: &StagingEvent, failures: &mut Vec<Rejection>) {
    // A blank source link is already a missing field.
    if !blank(&row.source_url) && !is_https(row.source_url.as_deref().unwrap_or_default()) {
        failures.push(Rejection::NotHttps("source_url"));
    }
    // A blank ticket link is no ticket link.
    if let Some(ticket) = row.ticket_url.as_deref()
        && !ticket.trim().is_empty()
        && !is_https(ticket)
    {
        failures.push(Rejection::NotHttps("ticket_url"));
    }
}

fn is_https(link: &str) -> bool {
    Url::parse(link.trim()).is_ok_and(|url| url.scheme() == "https" && url.host().is_some())
}

fn in_area(lat: f64, lng: f64) -> bool {
    (AREA_LAT.0..=AREA_LAT.1).contains(&lat) && (AREA_LNG.0..=AREA_LNG.1).contains(&lng)
}
