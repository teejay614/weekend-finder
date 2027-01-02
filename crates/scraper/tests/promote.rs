//! Plan 1, Task 5 (Issue #18): promotion from staging. PRD-001 FR-2, FR-3, FR-4, FR-5, NFR-1, NFR-2, NFR-3.
//!
//! Each test starts its own Postgres 16 with PostGIS in Docker, so the tests never share rows.
//! The run time is Fri Jan 8, 2027 at noon Eastern. Row A is "Family Bison Hike" at
//! Battelle Darby Creek, Sat Jan 9 from 10:00 to 11:30 AM Eastern, Free, from rec-parks
//! (rp-101). Row B is "family bison hike!" at the same venue from 10:15 AM, from
//! metro-parks (mp-7). Each test changes only what its criterion names.

use chrono::{DateTime, TimeZone, Utc};
use scraper::promote::{PromoteReport, promote};
use sqlx::postgres::PgPoolOptions;
use sqlx::types::Uuid;
use sqlx::{AssertSqlSafe, PgPool};
use testcontainers::ContainerAsync;
use testcontainers::ImageExt;
use testcontainers::runners::AsyncRunner;
use testcontainers_modules::postgres::Postgres;

/// A fresh database with the migrations applied. Keep the container alive while the pool is used.
async fn db() -> (ContainerAsync<Postgres>, PgPool) {
    let container = Postgres::default()
        .with_name("postgis/postgis")
        .with_tag("16-3.5")
        .start()
        .await
        .expect("start Postgres 16 with PostGIS (is Docker running?)");
    let port = container.get_host_port_ipv4(5432).await.unwrap();
    let url = format!("postgres://postgres:postgres@127.0.0.1:{port}/postgres");
    let pool = PgPoolOptions::new()
        .max_connections(4)
        .connect(&url)
        .await
        .expect("connect to the test database");
    scraper::db::migrate(&pool).await.expect("migrations run");
    add_source(&pool, "rec-parks", "ok").await;
    add_source(&pool, "metro-parks", "ok").await;
    (container, pool)
}

/// Fri Jan 8, 2027 at noon Eastern.
fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2027, 1, 8, 17, 0, 0).unwrap()
}

fn utc(y: i32, mo: u32, d: u32, h: u32, mi: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, mo, d, h, mi, 0).unwrap()
}

async fn add_source(pool: &PgPool, id: &str, terms: &str) {
    sqlx::query(
        "insert into source (id, name, base_url, terms_status, attribution_text, schedule)
         values ($1, $2, 'https://example.org/', $3, 'Listing from the sample source', 'daily')",
    )
    .bind(id)
    .bind(format!("Sample source {id}"))
    .bind(terms)
    .execute(pool)
    .await
    .unwrap();
}

/// One staging row, in the terms the tests change.
#[derive(Clone)]
struct Row {
    source: &'static str,
    event_id: &'static str,
    source_url: Option<String>,
    title: Option<&'static str>,
    starts: Option<&'static str>,
    ends: Option<&'static str>,
    all_day: bool,
    venue: Option<&'static str>,
    lat: f64,
    lng: f64,
    price_min: Option<i64>,
    price_max: Option<i64>,
    price_status: &'static str,
    ticket_url: Option<&'static str>,
    age_rule: &'static str,
    tags: Vec<&'static str>,
    indoor_outdoor: &'static str,
}

fn row_a() -> Row {
    Row {
        source: "rec-parks",
        event_id: "rp-101",
        source_url: Some("https://example.org/rec-parks/rp-101".into()),
        title: Some("Family Bison Hike"),
        starts: Some("2027-01-09T10:00:00-05:00"),
        ends: Some("2027-01-09T11:30:00-05:00"),
        all_day: false,
        venue: Some("Battelle Darby Creek"),
        lat: 39.89,
        lng: -83.21,
        price_min: None,
        price_max: None,
        price_status: "free",
        ticket_url: None,
        age_rule: "family",
        tags: vec!["family", "outdoors"],
        indoor_outdoor: "outdoor",
    }
}

fn row_b() -> Row {
    Row {
        source: "metro-parks",
        event_id: "mp-7",
        source_url: Some("https://example.org/metro-parks/mp-7".into()),
        title: Some("family bison hike!"),
        starts: Some("2027-01-09T10:15:00-05:00"),
        ends: Some("2027-01-09T11:45:00-05:00"),
        ..row_a()
    }
}

/// Writes the row to staging as pending and returns its id.
async fn stage(pool: &PgPool, row: &Row) -> i64 {
    sqlx::query_scalar(
        "insert into staging_event (source_id, source_event_id, source_url, title, starts_at, ends_at,
             all_day, venue_name, lat, lng, price_min, price_max, price_status, ticket_url, age_rule,
             tags, indoor_outdoor)
         values ($1, $2, $3, $4, $5::timestamptz, $6::timestamptz, $7, $8, $9, $10, $11, $12, $13,
             $14, $15, $16, $17)
         returning id",
    )
    .bind(row.source)
    .bind(row.event_id)
    .bind(row.source_url.as_deref())
    .bind(row.title)
    .bind(row.starts)
    .bind(row.ends)
    .bind(row.all_day)
    .bind(row.venue)
    .bind(row.lat)
    .bind(row.lng)
    .bind(row.price_min)
    .bind(row.price_max)
    .bind(row.price_status)
    .bind(row.ticket_url)
    .bind(row.age_rule)
    .bind(row.tags.iter().map(|t| t.to_string()).collect::<Vec<_>>())
    .bind(row.indoor_outdoor)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn run(pool: &PgPool) -> PromoteReport {
    promote(pool, now()).await.expect("promote runs")
}

fn report(promoted: u32, rejected: u32, merged: u32) -> PromoteReport {
    PromoteReport {
        promoted,
        rejected,
        merged,
    }
}

async fn count(pool: &PgPool, table: &str) -> i64 {
    sqlx::query_scalar(AssertSqlSafe(format!("select count(*) from {table}")))
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn status(pool: &PgPool, id: i64) -> String {
    sqlx::query_scalar("select status from staging_event where id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn rejections(pool: &PgPool, id: i64) -> serde_json::Value {
    sqlx::query_scalar("select rejections from staging_event where id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// The event that a source's listing belongs to.
async fn event_of(pool: &PgPool, source: &str, event_id: &str) -> Uuid {
    sqlx::query_scalar(
        "select event_id from event_source where source_id = $1 and source_event_id = $2",
    )
    .bind(source)
    .bind(event_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn event_times(pool: &PgPool, id: Uuid) -> (DateTime<Utc>, DateTime<Utc>) {
    sqlx::query_as("select starts_at, ends_at from event where id = $1")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn link_of(pool: &PgPool, source: &str, event_id: &str) -> String {
    sqlx::query_scalar(
        "select source_url from event_source where source_id = $1 and source_event_id = $2",
    )
    .bind(source)
    .bind(event_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Every row of a table as JSON, in a fixed order, so two snapshots can be compared.
async fn snapshot(pool: &PgPool, table: &str) -> serde_json::Value {
    sqlx::query_scalar(AssertSqlSafe(format!(
        "select coalesce(jsonb_agg(to_jsonb(t) order by to_jsonb(t)::text), '[]'::jsonb) from {table} t"
    )))
    .fetch_one(pool)
    .await
    .unwrap()
}

const LIVE_AND_STAGING: [&str; 5] = [
    "event",
    "event_source",
    "venue",
    "staging_event",
    "duplicate_link",
];

// AC-1
#[tokio::test]
async fn a_clean_row_becomes_one_event_with_one_source() {
    let (_db, pool) = db().await;
    let a = stage(&pool, &row_a()).await;

    let got = run(&pool).await;

    assert_eq!(got, report(1, 0, 0));
    assert_eq!(count(&pool, "event").await, 1);
    assert_eq!(count(&pool, "event_source").await, 1);
    assert_eq!(
        link_of(&pool, "rec-parks", "rp-101").await,
        "https://example.org/rec-parks/rp-101"
    );
    assert_eq!(status(&pool, a).await, "promoted");
}

// AC-2
#[tokio::test]
async fn the_event_carries_the_rows_facts_and_its_venue() {
    let (_db, pool) = db().await;
    let a = Row {
        price_min: Some(1000),
        price_max: Some(2500),
        price_status: "paid",
        ticket_url: Some("https://example.org/tickets/101"),
        ..row_a()
    };
    stage(&pool, &a).await;

    run(&pool).await;

    #[allow(clippy::type_complexity)]
    let (title, starts, ends, all_day, min, max, price, ticket, age, tags, io, venue): (
        String,
        DateTime<Utc>,
        DateTime<Utc>,
        bool,
        Option<i64>,
        Option<i64>,
        String,
        Option<String>,
        String,
        Vec<String>,
        String,
        Option<Uuid>,
    ) = sqlx::query_as(
        "select title, starts_at, ends_at, all_day, price_min, price_max, price_status, ticket_url,
                age_rule, tags, indoor_outdoor, venue_id from event",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(title, "Family Bison Hike");
    assert_eq!(starts, utc(2027, 1, 9, 15, 0));
    assert_eq!(ends, utc(2027, 1, 9, 16, 30));
    assert!(!all_day);
    assert_eq!((min, max), (Some(1000), Some(2500)));
    assert_eq!(price, "paid");
    assert_eq!(ticket.as_deref(), Some("https://example.org/tickets/101"));
    assert_eq!(age, "family");
    assert_eq!(tags, vec!["family", "outdoors"]);
    assert_eq!(io, "outdoor");

    let venue = venue.expect("the event has a venue");
    let (name, lat, lng): (String, Option<f64>, Option<f64>) =
        sqlx::query_as("select name, lat, lng from venue where id = $1")
            .bind(venue)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(name, "Battelle Darby Creek");
    assert_eq!((lat, lng), (Some(39.89), Some(-83.21)));
}

// AC-3
#[tokio::test]
async fn a_row_with_no_price_stays_unknown() {
    let (_db, pool) = db().await;
    stage(
        &pool,
        &Row {
            price_status: "unknown",
            ..row_a()
        },
    )
    .await;

    run(&pool).await;

    let (status, min, max): (String, Option<i64>, Option<i64>) =
        sqlx::query_as("select price_status, price_min, price_max from event")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(status, "unknown");
    assert_eq!((min, max), (None, None));
}

// AC-4
#[tokio::test]
async fn a_faulty_row_stays_in_staging_with_every_reason() {
    let (_db, pool) = db().await;
    let a = stage(
        &pool,
        &Row {
            title: None,
            ticket_url: Some("http://example.org/tickets/101"),
            ..row_a()
        },
    )
    .await;

    let got = run(&pool).await;

    assert_eq!(got, report(0, 1, 0));
    assert_eq!(status(&pool, a).await, "rejected");
    assert_eq!(
        rejections(&pool, a).await,
        serde_json::json!(["missing_field:title", "not_https:ticket_url"])
    );
    assert_eq!(count(&pool, "event").await, 0);
    assert_eq!(count(&pool, "event_source").await, 0);
}

// AC-5
#[tokio::test]
async fn each_row_is_checked_against_its_own_source() {
    let (_db, pool) = db().await;
    sqlx::query("update source set terms_status = 'off' where id = 'metro-parks'")
        .execute(&pool)
        .await
        .unwrap();
    let a = stage(&pool, &row_a()).await;
    let walk = stage(
        &pool,
        &Row {
            title: Some("Winter Tree ID Walk"),
            venue: Some("Highbanks Metro Park"),
            lat: 40.15,
            lng: -83.03,
            starts: Some("2027-01-09T13:00:00-05:00"),
            ends: Some("2027-01-09T14:00:00-05:00"),
            ..row_b()
        },
    )
    .await;

    let got = run(&pool).await;

    assert_eq!(got, report(1, 1, 0));
    assert_eq!(status(&pool, a).await, "promoted");
    assert_eq!(status(&pool, walk).await, "rejected");
    assert_eq!(
        rejections(&pool, walk).await,
        serde_json::json!(["source_not_allowed"])
    );
}

// AC-6
#[tokio::test]
async fn two_matching_rows_become_one_event_with_both_sources() {
    let (_db, pool) = db().await;
    let a = stage(&pool, &row_a()).await;
    let b = stage(&pool, &row_b()).await;

    let got = run(&pool).await;

    assert_eq!(got, report(2, 0, 1));
    assert_eq!(count(&pool, "event").await, 1);
    assert_eq!(count(&pool, "event_source").await, 2);
    assert_eq!(status(&pool, a).await, "promoted");
    assert_eq!(status(&pool, b).await, "promoted");
    let event = event_of(&pool, "metro-parks", "mp-7").await;
    assert_eq!(event, event_of(&pool, "rec-parks", "rp-101").await);
    let title: String = sqlx::query_scalar("select title from event")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(title, "Family Bison Hike", "the older row's facts are kept");
    assert_eq!(event_times(&pool, event).await.0, utc(2027, 1, 9, 15, 0));
}

// AC-7
#[tokio::test]
async fn a_merge_is_recorded_as_a_duplicate_link() {
    let (_db, pool) = db().await;
    let a = stage(&pool, &row_a()).await;
    let b = stage(&pool, &row_b()).await;

    run(&pool).await;

    let links: Vec<(Uuid, i64, i64)> =
        sqlx::query_as("select event_id, kept_staging_id, joined_staging_id from duplicate_link")
            .fetch_all(&pool)
            .await
            .unwrap();
    let event = event_of(&pool, "rec-parks", "rp-101").await;
    assert_eq!(links, vec![(event, a, b)]);
}

// AC-8
#[tokio::test]
async fn a_row_joins_an_event_made_in_an_earlier_run() {
    let (_db, pool) = db().await;
    stage(&pool, &row_a()).await;
    run(&pool).await;
    stage(&pool, &row_b()).await;

    let got = run(&pool).await;

    assert_eq!(got, report(1, 0, 1));
    assert_eq!(count(&pool, "event").await, 1);
    assert_eq!(
        event_of(&pool, "metro-parks", "mp-7").await,
        event_of(&pool, "rec-parks", "rp-101").await
    );
}

// AC-9
#[tokio::test]
async fn two_listings_from_one_source_can_merge() {
    let (_db, pool) = db().await;
    stage(&pool, &row_a()).await;
    stage(
        &pool,
        &Row {
            source: "rec-parks",
            event_id: "rp-102",
            source_url: Some("https://example.org/rec-parks/rp-102".into()),
            ..row_b()
        },
    )
    .await;

    let got = run(&pool).await;

    assert_eq!(got, report(2, 0, 1));
    assert_eq!(count(&pool, "event").await, 1);
    let sources: Vec<String> =
        sqlx::query_scalar("select source_id from event_source order by source_event_id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(sources, vec!["rec-parks", "rec-parks"]);
}

// AC-10
#[tokio::test]
async fn three_matching_rows_become_one_event_with_three_sources() {
    let (_db, pool) = db().await;
    stage(&pool, &row_a()).await;
    stage(&pool, &row_b()).await;
    stage(
        &pool,
        &Row {
            event_id: "rp-103",
            source_url: Some("https://example.org/rec-parks/rp-103".into()),
            starts: Some("2027-01-09T10:05:00-05:00"),
            ..row_a()
        },
    )
    .await;

    let got = run(&pool).await;

    assert_eq!(got, report(3, 0, 2));
    assert_eq!(count(&pool, "event").await, 1);
    assert_eq!(count(&pool, "event_source").await, 3);
}

// AC-11
#[tokio::test]
async fn different_titles_at_one_place_stay_two_events() {
    let (_db, pool) = db().await;
    stage(&pool, &row_a()).await;
    stage(
        &pool,
        &Row {
            title: Some("Family Owl Hike"),
            starts: Some("2027-01-09T10:00:00-05:00"),
            ..row_b()
        },
    )
    .await;

    let got = run(&pool).await;

    assert_eq!(got, report(2, 0, 0));
    assert_eq!(count(&pool, "event").await, 2);
    assert_eq!(count(&pool, "venue").await, 1);
}

// AC-12
#[tokio::test]
async fn a_row_matching_two_events_joins_the_closest_start() {
    let (_db, pool) = db().await;
    stage(&pool, &row_a()).await;
    run(&pool).await;
    stage(
        &pool,
        &Row {
            event_id: "rp-104",
            source_url: Some("https://example.org/rec-parks/rp-104".into()),
            starts: Some("2027-01-09T10:40:00-05:00"),
            ends: Some("2027-01-09T12:00:00-05:00"),
            ..row_a()
        },
    )
    .await;
    run(&pool).await;
    assert_eq!(count(&pool, "event").await, 2, "10:00 and 10:40 are apart");
    stage(
        &pool,
        &Row {
            starts: Some("2027-01-09T10:25:00-05:00"),
            ..row_b()
        },
    )
    .await;

    run(&pool).await;

    assert_eq!(count(&pool, "event").await, 2);
    assert_eq!(
        event_of(&pool, "metro-parks", "mp-7").await,
        event_of(&pool, "rec-parks", "rp-104").await
    );
}

// AC-13
#[tokio::test]
async fn a_listing_seen_again_updates_the_event_it_made() {
    let (_db, pool) = db().await;
    stage(&pool, &row_a()).await;
    run(&pool).await;
    stage(
        &pool,
        &Row {
            source_url: Some("https://example.org/rec-parks/rp-101?v=2".into()),
            starts: Some("2027-01-09T10:30:00-05:00"),
            ends: Some("2027-01-09T12:00:00-05:00"),
            ..row_a()
        },
    )
    .await;

    let got = run(&pool).await;

    assert_eq!(got, report(1, 0, 0));
    assert_eq!(count(&pool, "event").await, 1);
    assert_eq!(count(&pool, "event_source").await, 1);
    let event = event_of(&pool, "rec-parks", "rp-101").await;
    assert_eq!(event_times(&pool, event).await.0, utc(2027, 1, 9, 15, 30));
    assert_eq!(
        link_of(&pool, "rec-parks", "rp-101").await,
        "https://example.org/rec-parks/rp-101?v=2"
    );
}

// AC-14
#[tokio::test]
async fn a_joined_listing_seen_again_only_refreshes_its_link() {
    let (_db, pool) = db().await;
    stage(&pool, &row_a()).await;
    stage(&pool, &row_b()).await;
    run(&pool).await;
    stage(
        &pool,
        &Row {
            source_url: Some("https://example.org/metro-parks/mp-7?v=2".into()),
            starts: Some("2027-01-09T10:20:00-05:00"),
            ..row_b()
        },
    )
    .await;

    let got = run(&pool).await;

    assert_eq!(got, report(1, 0, 0));
    let event = event_of(&pool, "metro-parks", "mp-7").await;
    assert_eq!(event_times(&pool, event).await.0, utc(2027, 1, 9, 15, 0));
    assert_eq!(
        link_of(&pool, "metro-parks", "mp-7").await,
        "https://example.org/metro-parks/mp-7?v=2"
    );
    assert_eq!(count(&pool, "event").await, 1);
    assert_eq!(count(&pool, "duplicate_link").await, 1);
}

// AC-15
#[tokio::test]
async fn running_promote_twice_changes_nothing_the_second_time() {
    let (_db, pool) = db().await;
    stage(&pool, &row_a()).await;
    stage(&pool, &row_b()).await;
    stage(
        &pool,
        &Row {
            event_id: "rp-105",
            title: None,
            ..row_a()
        },
    )
    .await;
    assert_eq!(run(&pool).await, report(2, 1, 1));
    let mut before = Vec::new();
    for table in LIVE_AND_STAGING {
        before.push(snapshot(&pool, table).await);
    }

    let got = run(&pool).await;

    assert_eq!(got, report(0, 0, 0));
    for (table, was) in LIVE_AND_STAGING.iter().zip(before) {
        assert_eq!(snapshot(&pool, table).await, was, "{table} is unchanged");
    }
}

// AC-16
#[tokio::test]
async fn an_empty_staging_table_gives_an_empty_report() {
    let (_db, pool) = db().await;

    let got = run(&pool).await;

    assert_eq!(got, report(0, 0, 0));
    assert_eq!(count(&pool, "event").await, 0);
}

// AC-17
#[tokio::test]
async fn a_row_with_no_end_ends_at_1159_pm_eastern() {
    let (_db, pool) = db().await;
    stage(
        &pool,
        &Row {
            ends: None,
            ..row_a()
        },
    )
    .await;
    stage(
        &pool,
        &Row {
            event_id: "rp-201",
            source_url: Some("https://example.org/rec-parks/rp-201".into()),
            title: Some("Maple Syrup Sunday"),
            starts: Some("2027-03-14T10:00:00-04:00"),
            ends: None,
            ..row_a()
        },
    )
    .await;

    run(&pool).await;

    let hike = event_of(&pool, "rec-parks", "rp-101").await;
    assert_eq!(event_times(&pool, hike).await.1, utc(2027, 1, 10, 4, 59));
    let maple = event_of(&pool, "rec-parks", "rp-201").await;
    assert_eq!(
        event_times(&pool, maple).await.1,
        utc(2027, 3, 15, 3, 59),
        "11:59 PM Eastern on the day the clocks change is 03:59Z"
    );
}

// AC-18
#[tokio::test]
async fn one_venue_is_kept_for_names_that_clean_up_the_same() {
    let (_db, pool) = db().await;
    stage(&pool, &row_a()).await;
    stage(
        &pool,
        &Row {
            title: Some("Winter Tree ID Walk"),
            venue: Some("battelle darby creek."),
            lat: 39.90,
            lng: -83.22,
            starts: Some("2027-01-09T14:00:00-05:00"),
            ends: Some("2027-01-09T15:00:00-05:00"),
            ..row_b()
        },
    )
    .await;

    run(&pool).await;

    assert_eq!(count(&pool, "event").await, 2);
    let venues: Vec<(Uuid, Option<f64>, Option<f64>)> =
        sqlx::query_as("select id, lat, lng from venue")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(venues.len(), 1);
    assert_eq!((venues[0].1, venues[0].2), (Some(39.89), Some(-83.21)));
    let on_it: i64 = sqlx::query_scalar("select count(*) from event where venue_id = $1")
        .bind(venues[0].0)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(on_it, 2);
}

// AC-19
#[tokio::test]
async fn a_failed_run_leaves_the_tables_as_they_were() {
    let (_db, pool) = db().await;
    let a = stage(&pool, &row_a()).await;
    let b = stage(&pool, &row_b()).await;
    sqlx::query("drop table duplicate_link")
        .execute(&pool)
        .await
        .unwrap();

    let got = promote(&pool, now()).await;

    assert!(
        got.is_err(),
        "the run fails when the merge can't be recorded"
    );
    assert_eq!(status(&pool, a).await, "pending");
    assert_eq!(status(&pool, b).await, "pending");
    assert_eq!(count(&pool, "event").await, 0);
    assert_eq!(count(&pool, "event_source").await, 0);
    assert_eq!(count(&pool, "venue").await, 0);
}

// AC-19 (QA gap 1): the failure comes after A's event, link and venue are written, so only one
// transaction per run can leave the tables as they were.
#[tokio::test]
async fn a_run_that_fails_after_its_first_writes_is_rolled_back() {
    let (_db, pool) = db().await;
    let a = stage(&pool, &row_a()).await;
    let b = stage(&pool, &row_b()).await;
    sqlx::query(
        "create function refuse_link() returns trigger language plpgsql as
         $$ begin raise exception 'the merge cannot be recorded'; end $$",
    )
    .execute(&pool)
    .await
    .unwrap();
    sqlx::query(
        "create trigger refuse_link before insert on duplicate_link
         for each row execute function refuse_link()",
    )
    .execute(&pool)
    .await
    .unwrap();

    let got = promote(&pool, now()).await;

    let err = got.expect_err("the run fails when the merge can't be recorded");
    assert!(
        err.to_string().contains("the merge cannot be recorded"),
        "it fails at the merge, after A's writes: {err}"
    );
    assert_eq!(status(&pool, a).await, "pending");
    assert_eq!(status(&pool, b).await, "pending");
    assert_eq!(count(&pool, "event").await, 0);
    assert_eq!(count(&pool, "event_source").await, 0);
    assert_eq!(count(&pool, "venue").await, 0);
}

// AC-17 (QA gap 2): the start day is the Eastern day, not the UTC one.
#[tokio::test]
async fn an_evening_row_with_no_end_ends_that_eastern_night() {
    let (_db, pool) = db().await;
    stage(
        &pool,
        &Row {
            title: Some("Winter Stargazing"),
            starts: Some("2027-01-09T20:30:00-05:00"),
            ends: None,
            ..row_a()
        },
    )
    .await;

    run(&pool).await;

    let event = event_of(&pool, "rec-parks", "rp-101").await;
    assert_eq!(
        event_times(&pool, event).await.1,
        utc(2027, 1, 10, 4, 59),
        "8:30 PM Eastern on Jan 9 (01:30Z Jan 10) ends at 11:59 PM Eastern Jan 9"
    );
}

// AC-2 (QA gap 3): the all-day flag is carried, not left at its default.
#[tokio::test]
async fn an_all_day_row_becomes_an_all_day_event() {
    let (_db, pool) = db().await;
    stage(
        &pool,
        &Row {
            all_day: true,
            starts: Some("2027-01-09T00:00:00-05:00"),
            ends: None,
            ..row_a()
        },
    )
    .await;

    run(&pool).await;

    let (all_day, ends): (bool, DateTime<Utc>) =
        sqlx::query_as("select all_day, ends_at from event")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert!(all_day);
    assert_eq!(ends, utc(2027, 1, 10, 4, 59));
}

// AC-18 (QA gap 4): a venue from an earlier run is reused too.
#[tokio::test]
async fn a_venue_from_an_earlier_run_is_reused() {
    let (_db, pool) = db().await;
    stage(&pool, &row_a()).await;
    run(&pool).await;
    stage(
        &pool,
        &Row {
            title: Some("Winter Tree ID Walk"),
            venue: Some("battelle darby creek."),
            lat: 39.90,
            lng: -83.22,
            starts: Some("2027-01-09T14:00:00-05:00"),
            ends: Some("2027-01-09T15:00:00-05:00"),
            ..row_b()
        },
    )
    .await;

    run(&pool).await;

    assert_eq!(count(&pool, "event").await, 2);
    let venues: Vec<(Uuid, Option<f64>, Option<f64>)> =
        sqlx::query_as("select id, lat, lng from venue")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(venues.len(), 1);
    assert_eq!((venues[0].1, venues[0].2), (Some(39.89), Some(-83.21)));
    let on_it: i64 = sqlx::query_scalar("select count(*) from event where venue_id = $1")
        .bind(venues[0].0)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(on_it, 2);
}

// AC-13 (QA gap 5): a listing seen again brings its other newer facts too.
#[tokio::test]
async fn a_listing_seen_again_brings_its_new_title_price_and_ticket() {
    let (_db, pool) = db().await;
    stage(&pool, &row_a()).await;
    run(&pool).await;
    stage(
        &pool,
        &Row {
            title: Some("Family Bison Hike (Moved Inside)"),
            price_min: Some(500),
            price_max: Some(500),
            price_status: "paid",
            ticket_url: Some("https://example.org/tickets/101"),
            ..row_a()
        },
    )
    .await;

    run(&pool).await;

    let (title, min, status, ticket): (String, Option<i64>, String, Option<String>) =
        sqlx::query_as("select title, price_min, price_status, ticket_url from event")
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(title, "Family Bison Hike (Moved Inside)");
    assert_eq!(min, Some(500));
    assert_eq!(status, "paid");
    assert_eq!(ticket.as_deref(), Some("https://example.org/tickets/101"));
}

// AC-5 (QA gap 6): a source that still needs permission is not allowed either.
#[tokio::test]
async fn a_source_that_needs_permission_is_rejected() {
    let (_db, pool) = db().await;
    sqlx::query("update source set terms_status = 'needs_permission' where id = 'metro-parks'")
        .execute(&pool)
        .await
        .unwrap();
    let b = stage(&pool, &row_b()).await;

    let got = run(&pool).await;

    assert_eq!(got, report(0, 1, 0));
    assert_eq!(
        rejections(&pool, b).await,
        serde_json::json!(["source_not_allowed"])
    );
}

// AC-7 and AC-10 (QA gap 7): every joined row gets its own duplicate link.
#[tokio::test]
async fn a_three_row_merge_records_one_link_per_joined_row() {
    let (_db, pool) = db().await;
    stage(&pool, &row_a()).await;
    let b = stage(&pool, &row_b()).await;
    let c = stage(
        &pool,
        &Row {
            event_id: "rp-103",
            source_url: Some("https://example.org/rec-parks/rp-103".into()),
            starts: Some("2027-01-09T10:05:00-05:00"),
            ..row_a()
        },
    )
    .await;

    run(&pool).await;

    let event = event_of(&pool, "rec-parks", "rp-101").await;
    let joined: Vec<(Uuid, i64)> = sqlx::query_as(
        "select event_id, joined_staging_id from duplicate_link order by joined_staging_id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(joined, vec![(event, b), (event, c)]);
}
