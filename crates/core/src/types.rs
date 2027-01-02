//! Shared types for staging rows, sources and live events (plan 1, Task 3).

use chrono::{DateTime, Utc};
use url::Url;
use uuid::Uuid;

/// How a listing is priced. A missing price is `Unknown`, never `Free`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceStatus {
    Free,
    Paid,
    Unknown,
}

/// Who an event is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AgeRule {
    AllAges,
    Family,
    Adults21,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndoorOutdoor {
    Indoor,
    Outdoor,
    Both,
    Unknown,
}

/// Whether a source's terms let the app collect from it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TermsStatus {
    Ok,
    NeedsPermission,
    Off,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Source {
    pub id: String,
    pub name: String,
    pub base_url: Url,
    pub terms_status: TermsStatus,
    pub attribution_text: String,
}

/// A raw row from a scraper run, before the staging checks. Any field a
/// source might leave out is optional here; `check` decides if it's usable.
#[derive(Debug, Clone, PartialEq)]
pub struct StagingEvent {
    pub source_id: String,
    pub source_event_id: String,
    pub source_url: Option<String>,
    pub ticket_url: Option<String>,
    pub title: Option<String>,
    pub starts_at: Option<DateTime<Utc>>,
    pub ends_at: Option<DateTime<Utc>>,
    pub all_day: bool,
    pub venue_name: Option<String>,
    pub lat: Option<f64>,
    pub lng: Option<f64>,
    pub price_min_cents: Option<i64>,
    pub price_max_cents: Option<i64>,
    pub price_status: PriceStatus,
    pub age_rule: AgeRule,
    pub tags: Vec<String>,
    pub indoor_outdoor: IndoorOutdoor,
}

/// Why a staging row can't become a live event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rejection {
    MissingField(&'static str),
    SourceNotAllowed,
    EndsBeforeStart,
    AlreadyOver,
    PriceRangeInverted,
    NegativePrice,
    FreeWithPrice,
    AdultsWithFamilyTag,
    NotHttps(&'static str),
    OutsideArea,
}

impl Rejection {
    /// The short code stored in a staging row's `rejections`, like
    /// `missing_field:title` or `source_not_allowed` (Task 5).
    pub fn code(&self) -> String {
        match self {
            Rejection::MissingField(field) => format!("missing_field:{field}"),
            Rejection::SourceNotAllowed => "source_not_allowed".into(),
            Rejection::EndsBeforeStart => "ends_before_start".into(),
            Rejection::AlreadyOver => "already_over".into(),
            Rejection::PriceRangeInverted => "price_range_inverted".into(),
            Rejection::NegativePrice => "negative_price".into(),
            Rejection::FreeWithPrice => "free_with_price".into(),
            Rejection::AdultsWithFamilyTag => "adults_with_family_tag".into(),
            Rejection::NotHttps(field) => format!("not_https:{field}"),
            Rejection::OutsideArea => "outside_area".into(),
        }
    }
}

/// A live event, as the feed (Task 8) reads it.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub id: Uuid,
    pub title: String,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub all_day: bool,
    pub venue_name: String,
    pub lat: f64,
    pub lng: f64,
    pub price_min_cents: Option<i64>,
    pub price_max_cents: Option<i64>,
    pub price_status: PriceStatus,
    pub age_rule: AgeRule,
    pub tags: Vec<String>,
    pub indoor_outdoor: IndoorOutdoor,
    pub sources: Vec<EventSourceRef>,
}

/// One source that listed an event, with the link back to its page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EventSourceRef {
    pub source_name: String,
    pub source_url: String,
}
