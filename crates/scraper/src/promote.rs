//! Promotion from staging (plan 1, Task 5; PRD-001 FR-4, FR-5).
//!
//! One run reads every pending staging row, oldest first, inside one
//! transaction. Each row is checked against its own source. A row that fails
//! is rejected with every reason. A row that passes is, in this order:
//!
//! 1. a listing already live (same source and source event id): nothing new is
//!    made, its link is refreshed, and the event takes its newer facts only if
//!    that listing made the event;
//! 2. a match for a live event (Task 4's `same_event` against the rows behind
//!    each live event): it joins the event with the closest start, and the
//!    merge is recorded in `duplicate_link`;
//! 3. otherwise a new event, at a venue reused by cleaned name or created.

use std::collections::HashMap;

use chrono::{DateTime, NaiveTime, TimeZone, Utc};
use chrono_tz::America::New_York;
use sqlx::types::Uuid;
use sqlx::{PgPool, Postgres, Transaction};
use url::Url;
use weekend_core::checks::check;
use weekend_core::dedupe::{clean_name, same_event};
use weekend_core::types::{AgeRule, IndoorOutdoor, PriceStatus, Source, StagingEvent, TermsStatus};

/// What one run did. `promoted` counts rows that reached the live tables,
/// `merged` those among them that joined an event they didn't make.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PromoteReport {
    pub promoted: u32,
    pub rejected: u32,
    pub merged: u32,
}

/// Promotes every pending staging row. If any write fails the whole run is
/// rolled back and the error returned, so the tables are as they were.
pub async fn promote(pool: &PgPool, now: DateTime<Utc>) -> sqlx::Result<PromoteReport> {
    let mut tx = pool.begin().await?;
    let sources = load_sources(&mut tx).await?;
    let mut live = load_live(&mut tx).await?;
    let mut venues = load_venues(&mut tx).await?;
    let pending = load_rows(&mut tx, PENDING).await?;
    let mut report = PromoteReport::default();

    for staged in pending {
        let checked = match sources.get(&staged.row.source_id) {
            Some(source) => check(&staged.row, source, now),
            None => Err(vec![weekend_core::types::Rejection::SourceNotAllowed]),
        };
        if let Err(reasons) = checked {
            let codes: Vec<String> = reasons.iter().map(|r| r.code()).collect();
            sqlx::query(
                "update staging_event set status = 'rejected', rejections = $2 where id = $1",
            )
            .bind(staged.id)
            .bind(serde_json::json!(codes))
            .execute(&mut *tx)
            .await?;
            report.rejected += 1;
            continue;
        }

        let promoted_id = staged.id;
        let key = staged.listing();
        if let Some(known) = live.get(&key).map(|c| (c.event_id, c.made_event)) {
            let (event_id, made_event) = known;
            refresh_link(&mut tx, &staged).await?;
            if made_event {
                let venue_id = venue_for(&mut tx, &mut venues, &staged).await?;
                update_event(&mut tx, event_id, venue_id, &staged).await?;
            }
            live.insert(
                key,
                Candidate {
                    event_id,
                    made_event,
                    staged,
                },
            );
        } else if let Some(matched) = closest_match(&live, &staged.row) {
            let (event_id, kept_id) = (matched.event_id, matched.staged.id);
            add_link(&mut tx, event_id, &staged).await?;
            sqlx::query(
                "insert into duplicate_link (event_id, kept_staging_id, joined_staging_id)
                 values ($1, $2, $3)",
            )
            .bind(event_id)
            .bind(kept_id)
            .bind(staged.id)
            .execute(&mut *tx)
            .await?;
            report.merged += 1;
            live.insert(
                key,
                Candidate {
                    event_id,
                    made_event: false,
                    staged,
                },
            );
        } else {
            let venue_id = venue_for(&mut tx, &mut venues, &staged).await?;
            let event_id = insert_event(&mut tx, venue_id, &staged).await?;
            add_link(&mut tx, event_id, &staged).await?;
            live.insert(
                key,
                Candidate {
                    event_id,
                    made_event: true,
                    staged,
                },
            );
        }
        sqlx::query("update staging_event set status = 'promoted' where id = $1")
            .bind(promoted_id)
            .execute(&mut *tx)
            .await?;
        report.promoted += 1;
    }

    tx.commit().await?;
    Ok(report)
}

/// A staging row as the run reads it.
struct Staged {
    id: i64,
    row: StagingEvent,
    venue_address: Option<String>,
    fetched_at: DateTime<Utc>,
}

impl Staged {
    fn listing(&self) -> (String, String) {
        (self.row.source_id.clone(), self.row.source_event_id.clone())
    }
}

/// The newest row behind one live listing, and the event it belongs to.
struct Candidate {
    event_id: Uuid,
    made_event: bool,
    staged: Staged,
}

/// The live row that a new row matches, with the closest start; on a tie,
/// the one staged first.
fn closest_match<'a>(
    live: &'a HashMap<(String, String), Candidate>,
    row: &StagingEvent,
) -> Option<&'a Candidate> {
    let start = row.starts_at?;
    live.values()
        .filter(|c| same_event(&c.staged.row, row))
        .min_by_key(|c| {
            let gap = c.staged.row.starts_at.map(|s| (s - start).abs());
            (gap, c.staged.id)
        })
}

const PENDING: &str = "s.status = 'pending'";

const ROW_COLUMNS: &str =
    "s.id, s.source_id, s.source_event_id, s.source_url, s.ticket_url, s.title,
    s.starts_at, s.ends_at, s.all_day, s.venue_name, s.venue_address, s.lat, s.lng, s.price_min,
    s.price_max, s.price_status, s.age_rule, s.tags, s.indoor_outdoor, s.fetched_at";

#[derive(sqlx::FromRow)]
struct StagingRecord {
    id: i64,
    source_id: String,
    source_event_id: String,
    source_url: Option<String>,
    ticket_url: Option<String>,
    title: Option<String>,
    starts_at: Option<DateTime<Utc>>,
    ends_at: Option<DateTime<Utc>>,
    all_day: bool,
    venue_name: Option<String>,
    venue_address: Option<String>,
    lat: Option<f64>,
    lng: Option<f64>,
    price_min: Option<i64>,
    price_max: Option<i64>,
    price_status: String,
    age_rule: String,
    tags: Vec<String>,
    indoor_outdoor: String,
    fetched_at: DateTime<Utc>,
}

impl From<StagingRecord> for Staged {
    fn from(r: StagingRecord) -> Self {
        Staged {
            id: r.id,
            venue_address: r.venue_address,
            fetched_at: r.fetched_at,
            row: StagingEvent {
                source_id: r.source_id,
                source_event_id: r.source_event_id,
                source_url: r.source_url,
                ticket_url: r.ticket_url,
                title: r.title,
                starts_at: r.starts_at,
                ends_at: r.ends_at,
                all_day: r.all_day,
                venue_name: r.venue_name,
                lat: r.lat,
                lng: r.lng,
                price_min_cents: r.price_min,
                price_max_cents: r.price_max,
                price_status: price_status(&r.price_status),
                age_rule: age_rule(&r.age_rule),
                tags: r.tags,
                indoor_outdoor: indoor_outdoor(&r.indoor_outdoor),
            },
        }
    }
}

async fn load_rows(tx: &mut Transaction<'_, Postgres>, filter: &str) -> sqlx::Result<Vec<Staged>> {
    let sql = format!("select {ROW_COLUMNS} from staging_event s where {filter} order by s.id");
    let records: Vec<StagingRecord> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(&mut **tx)
        .await?;
    Ok(records.into_iter().map(Staged::from).collect())
}

/// Every live listing with the newest promoted row behind it. A listing made
/// its event unless one of its rows joined through `duplicate_link`.
async fn load_live(
    tx: &mut Transaction<'_, Postgres>,
) -> sqlx::Result<HashMap<(String, String), Candidate>> {
    let sql = format!(
        "select distinct on (s.source_id, s.source_event_id) {ROW_COLUMNS}, es.event_id,
             not exists (
                 select 1 from duplicate_link d join staging_event j on j.id = d.joined_staging_id
                 where j.source_id = es.source_id and j.source_event_id = es.source_event_id
             ) as made_event
         from event_source es
         join staging_event s on s.source_id = es.source_id
             and s.source_event_id = es.source_event_id and s.status = 'promoted'
         order by s.source_id, s.source_event_id, s.id desc"
    );
    #[derive(sqlx::FromRow)]
    struct LiveRecord {
        #[sqlx(flatten)]
        row: StagingRecord,
        event_id: Uuid,
        made_event: bool,
    }
    let records: Vec<LiveRecord> = sqlx::query_as(sqlx::AssertSqlSafe(sql))
        .fetch_all(&mut **tx)
        .await?;
    Ok(records
        .into_iter()
        .map(|r| {
            let staged = Staged::from(r.row);
            (
                staged.listing(),
                Candidate {
                    event_id: r.event_id,
                    made_event: r.made_event,
                    staged,
                },
            )
        })
        .collect())
}

async fn load_sources(tx: &mut Transaction<'_, Postgres>) -> sqlx::Result<HashMap<String, Source>> {
    let records: Vec<(String, String, String, String, String)> =
        sqlx::query_as("select id, name, base_url, terms_status, attribution_text from source")
            .fetch_all(&mut **tx)
            .await?;
    records
        .into_iter()
        .map(|(id, name, base_url, terms, attribution_text)| {
            let base_url = Url::parse(&base_url).map_err(|e| sqlx::Error::Decode(Box::new(e)))?;
            let terms_status = match terms.as_str() {
                "ok" => TermsStatus::Ok,
                "needs_permission" => TermsStatus::NeedsPermission,
                _ => TermsStatus::Off,
            };
            let source = Source {
                id: id.clone(),
                name,
                base_url,
                terms_status,
                attribution_text,
            };
            Ok((id, source))
        })
        .collect()
}

/// Venues by cleaned name. When two already clean up the same, the first seen wins.
async fn load_venues(tx: &mut Transaction<'_, Postgres>) -> sqlx::Result<HashMap<String, Uuid>> {
    let records: Vec<(Uuid, String)> =
        sqlx::query_as("select id, name from venue order by first_seen_at desc, id desc")
            .fetch_all(&mut **tx)
            .await?;
    Ok(records
        .into_iter()
        .filter_map(|(id, name)| clean_name(&name).map(|n| (n, id)))
        .collect())
}

/// The venue for a passing row: one whose name cleans up the same, or a new
/// one with the row's name, address, place and indoor/outdoor.
async fn venue_for(
    tx: &mut Transaction<'_, Postgres>,
    venues: &mut HashMap<String, Uuid>,
    staged: &Staged,
) -> sqlx::Result<Option<Uuid>> {
    let Some(name) = staged.row.venue_name.as_deref().map(str::trim) else {
        return Ok(None);
    };
    let Some(key) = clean_name(name) else {
        return Ok(None);
    };
    if let Some(id) = venues.get(&key) {
        return Ok(Some(*id));
    }
    let id: Uuid = sqlx::query_scalar(
        "insert into venue (name, address, lat, lng, indoor_outdoor)
         values ($1, $2, $3, $4, $5) returning id",
    )
    .bind(name)
    .bind(staged.venue_address.as_deref())
    .bind(staged.row.lat)
    .bind(staged.row.lng)
    .bind(indoor_outdoor_text(staged.row.indoor_outdoor))
    .fetch_one(&mut **tx)
    .await?;
    venues.insert(key, id);
    Ok(Some(id))
}

/// A row with no end time ends at 11:59 PM Eastern on its start day.
fn end_of(row: &StagingEvent) -> Option<DateTime<Utc>> {
    if let Some(end) = row.ends_at {
        return Some(end);
    }
    let start = row.starts_at?;
    let day = start.with_timezone(&New_York).date_naive();
    let last_minute = day.and_time(NaiveTime::from_hms_opt(23, 59, 0)?);
    New_York
        .from_local_datetime(&last_minute)
        .earliest()
        .map(|t| t.with_timezone(&Utc))
}

/// A blank ticket link is no ticket link.
fn ticket_of(row: &StagingEvent) -> Option<&str> {
    row.ticket_url
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
}

async fn insert_event(
    tx: &mut Transaction<'_, Postgres>,
    venue_id: Option<Uuid>,
    staged: &Staged,
) -> sqlx::Result<Uuid> {
    let row = &staged.row;
    sqlx::query_scalar(
        "insert into event (venue_id, title, starts_at, ends_at, all_day, price_min, price_max,
             price_status, ticket_url, age_rule, tags, indoor_outdoor, fetched_at)
         values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13)
         returning id",
    )
    .bind(venue_id)
    .bind(row.title.as_deref().map(str::trim))
    .bind(row.starts_at)
    .bind(end_of(row))
    .bind(row.all_day)
    .bind(row.price_min_cents)
    .bind(row.price_max_cents)
    .bind(price_status_text(row.price_status))
    .bind(ticket_of(row))
    .bind(age_rule_text(row.age_rule))
    .bind(&row.tags)
    .bind(indoor_outdoor_text(row.indoor_outdoor))
    .bind(staged.fetched_at)
    .fetch_one(&mut **tx)
    .await
}

async fn update_event(
    tx: &mut Transaction<'_, Postgres>,
    event_id: Uuid,
    venue_id: Option<Uuid>,
    staged: &Staged,
) -> sqlx::Result<()> {
    let row = &staged.row;
    sqlx::query(
        "update event set venue_id = $2, title = $3, starts_at = $4, ends_at = $5, all_day = $6,
             price_min = $7, price_max = $8, price_status = $9, ticket_url = $10, age_rule = $11,
             tags = $12, indoor_outdoor = $13, fetched_at = $14
         where id = $1",
    )
    .bind(event_id)
    .bind(venue_id)
    .bind(row.title.as_deref().map(str::trim))
    .bind(row.starts_at)
    .bind(end_of(row))
    .bind(row.all_day)
    .bind(row.price_min_cents)
    .bind(row.price_max_cents)
    .bind(price_status_text(row.price_status))
    .bind(ticket_of(row))
    .bind(age_rule_text(row.age_rule))
    .bind(&row.tags)
    .bind(indoor_outdoor_text(row.indoor_outdoor))
    .bind(staged.fetched_at)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn add_link(
    tx: &mut Transaction<'_, Postgres>,
    event_id: Uuid,
    staged: &Staged,
) -> sqlx::Result<()> {
    sqlx::query(
        "insert into event_source (event_id, source_id, source_event_id, source_url, fetched_at)
         values ($1, $2, $3, $4, $5)",
    )
    .bind(event_id)
    .bind(&staged.row.source_id)
    .bind(&staged.row.source_event_id)
    .bind(staged.row.source_url.as_deref().map(str::trim))
    .bind(staged.fetched_at)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

async fn refresh_link(tx: &mut Transaction<'_, Postgres>, staged: &Staged) -> sqlx::Result<()> {
    sqlx::query(
        "update event_source set source_url = $3, fetched_at = $4
         where source_id = $1 and source_event_id = $2",
    )
    .bind(&staged.row.source_id)
    .bind(&staged.row.source_event_id)
    .bind(staged.row.source_url.as_deref().map(str::trim))
    .bind(staged.fetched_at)
    .execute(&mut **tx)
    .await?;
    Ok(())
}

fn price_status(text: &str) -> PriceStatus {
    match text {
        "free" => PriceStatus::Free,
        "paid" => PriceStatus::Paid,
        _ => PriceStatus::Unknown,
    }
}

fn price_status_text(status: PriceStatus) -> &'static str {
    match status {
        PriceStatus::Free => "free",
        PriceStatus::Paid => "paid",
        PriceStatus::Unknown => "unknown",
    }
}

fn age_rule(text: &str) -> AgeRule {
    match text {
        "family" => AgeRule::Family,
        "adults_21" => AgeRule::Adults21,
        _ => AgeRule::AllAges,
    }
}

fn age_rule_text(rule: AgeRule) -> &'static str {
    match rule {
        AgeRule::AllAges => "all_ages",
        AgeRule::Family => "family",
        AgeRule::Adults21 => "adults_21",
    }
}

fn indoor_outdoor(text: &str) -> IndoorOutdoor {
    match text {
        "indoor" => IndoorOutdoor::Indoor,
        "outdoor" => IndoorOutdoor::Outdoor,
        "both" => IndoorOutdoor::Both,
        _ => IndoorOutdoor::Unknown,
    }
}

fn indoor_outdoor_text(place: IndoorOutdoor) -> &'static str {
    match place {
        IndoorOutdoor::Indoor => "indoor",
        IndoorOutdoor::Outdoor => "outdoor",
        IndoorOutdoor::Both => "both",
        IndoorOutdoor::Unknown => "unknown",
    }
}
