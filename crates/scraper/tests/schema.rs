//! Plan 1, Task 2 (Issue #9): the first database migration. PRD-001 FR-2, NFR-1, NFR-2, NFR-6.
//!
//! Each test starts its own Postgres 16 with PostGIS in Docker, so the tests never share rows.

use chrono::{DateTime, TimeZone, Utc};
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use testcontainers::ContainerAsync;
use testcontainers::ImageExt;
use testcontainers::runners::AsyncRunner;
use testcontainers_modules::postgres::Postgres;

// Task 5 (Issue #18) added duplicate_link.
const TABLES: [&str; 7] = [
    "duplicate_link",
    "event",
    "event_source",
    "forecast",
    "source",
    "staging_event",
    "venue",
];

/// A fresh, empty database. Keep the container alive for as long as the pool is used.
async fn empty_db() -> (ContainerAsync<Postgres>, PgPool) {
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
    (container, pool)
}

/// A fresh database with the migrations applied.
async fn migrated_db() -> (ContainerAsync<Postgres>, PgPool) {
    let (container, pool) = empty_db().await;
    scraper::db::migrate(&pool).await.expect("migrations run");
    (container, pool)
}

async fn tables(pool: &PgPool) -> Vec<String> {
    sqlx::query_scalar(
        "select table_name::text from information_schema.tables
         where table_schema = 'public' and table_type = 'BASE TABLE'
           and table_name <> '_sqlx_migrations' and table_name <> 'spatial_ref_sys'
         order by table_name",
    )
    .fetch_all(pool)
    .await
    .unwrap()
}

/// The sample source used by most tests (Columbus Rec and Parks, a made-up attribution).
async fn add_source(pool: &PgPool, id: &str) {
    sqlx::query(
        "insert into source (id, name, base_url, terms_status, attribution_text, schedule)
         values ($1, $2, 'https://example.org/', 'ok', 'Listing from the sample source', 'daily')",
    )
    .bind(id)
    .bind(format!("Sample source {id}"))
    .execute(pool)
    .await
    .unwrap();
}

/// A live event with no price, Sat Jan 9, 2027 from 10 AM to noon Eastern. Returns its id.
async fn add_event(pool: &PgPool, title: &str) -> sqlx::types::Uuid {
    sqlx::query_scalar(
        "insert into event (title, starts_at, ends_at)
         values ($1, '2027-01-09T10:00:00-05:00', '2027-01-09T12:00:00-05:00') returning id",
    )
    .bind(title)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn add_event_source(
    pool: &PgPool,
    event_id: sqlx::types::Uuid,
    source_id: &str,
    source_event_id: &str,
) -> Result<sqlx::postgres::PgQueryResult, sqlx::Error> {
    sqlx::query(
        "insert into event_source (event_id, source_id, source_event_id, source_url)
         values ($1, $2, $3, 'https://example.org/events/' || $3)",
    )
    .bind(event_id)
    .bind(source_id)
    .bind(source_event_id)
    .execute(pool)
    .await
}

fn sql_state(err: &sqlx::Error) -> String {
    err.as_database_error()
        .and_then(|e| e.code())
        .map(|c| c.into_owned())
        .unwrap_or_else(|| panic!("expected a database error, got {err:?}"))
}

const UNIQUE_VIOLATION: &str = "23505";
const NOT_NULL_VIOLATION: &str = "23502";
const CHECK_VIOLATION: &str = "23514";

// AC-1
#[tokio::test]
async fn migrations_create_the_six_tables_with_postgis_on() {
    let (_db, pool) = empty_db().await;

    scraper::db::migrate(&pool)
        .await
        .expect("migrations succeed on a fresh database");

    assert_eq!(tables(&pool).await, TABLES);
    let postgis: Option<String> =
        sqlx::query_scalar("select extversion from pg_extension where extname = 'postgis'")
            .fetch_optional(&pool)
            .await
            .unwrap();
    assert!(postgis.is_some(), "the postgis extension is on");
}

// AC-2
#[tokio::test]
async fn running_the_migrations_again_changes_nothing() {
    let (_db, pool) = migrated_db().await;
    add_source(&pool, "rec-parks").await;
    let applied_before: i64 = sqlx::query_scalar("select count(*) from _sqlx_migrations")
        .fetch_one(&pool)
        .await
        .unwrap();

    scraper::db::migrate(&pool)
        .await
        .expect("a second run is not an error");

    let applied_after: i64 = sqlx::query_scalar("select count(*) from _sqlx_migrations")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(applied_after, applied_before);
    assert_eq!(tables(&pool).await, TABLES);
    let sources: i64 = sqlx::query_scalar("select count(*) from source")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(sources, 1, "existing rows are kept");
}

// AC-3
#[tokio::test]
async fn the_same_source_event_cannot_be_stored_twice() {
    let (_db, pool) = migrated_db().await;
    add_source(&pool, "rec-parks").await;
    let first = add_event(&pool, "Family Bison Hike").await;
    let second = add_event(&pool, "Family Bison Hike again").await;
    add_event_source(&pool, first, "rec-parks", "4417")
        .await
        .unwrap();

    let err = add_event_source(&pool, second, "rec-parks", "4417")
        .await
        .expect_err("a second rec-parks 4417 row is refused");

    assert_eq!(sql_state(&err), UNIQUE_VIOLATION);
}

// AC-4
#[tokio::test]
async fn the_same_event_id_from_another_source_is_a_different_listing() {
    let (_db, pool) = migrated_db().await;
    add_source(&pool, "rec-parks").await;
    add_source(&pool, "metro-parks").await;
    let event = add_event(&pool, "Family Bison Hike").await;
    add_event_source(&pool, event, "rec-parks", "4417")
        .await
        .unwrap();

    add_event_source(&pool, event, "metro-parks", "4417")
        .await
        .expect("another source's 4417 is accepted");

    let links: i64 = sqlx::query_scalar("select count(*) from event_source where event_id = $1")
        .bind(event)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(links, 2);
}

// AC-5
#[tokio::test]
async fn an_event_source_without_a_link_is_rejected() {
    let (_db, pool) = migrated_db().await;
    add_source(&pool, "rec-parks").await;
    let event = add_event(&pool, "Family Bison Hike").await;

    let err = sqlx::query(
        "insert into event_source (event_id, source_id, source_event_id) values ($1, 'rec-parks', '4417')",
    )
    .bind(event)
    .execute(&pool)
    .await
    .expect_err("a row with no source_url is refused");
    assert_eq!(sql_state(&err), NOT_NULL_VIOLATION);

    let err = sqlx::query(
        "insert into event_source (event_id, source_id, source_event_id, source_url)
         values ($1, 'rec-parks', '4418', '')",
    )
    .bind(event)
    .execute(&pool)
    .await
    .expect_err("an empty source_url is no link either");
    assert_eq!(sql_state(&err), CHECK_VIOLATION);
}

// AC-6
#[tokio::test]
async fn an_eastern_start_time_reads_back_in_utc() {
    let (_db, pool) = migrated_db().await;
    let id = add_event(&pool, "Family Bison Hike").await;

    let starts_at: DateTime<Utc> = sqlx::query_scalar("select starts_at from event where id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();

    assert_eq!(
        starts_at,
        Utc.with_ymd_and_hms(2027, 1, 9, 15, 0, 0).unwrap()
    );
    let column_type: String = sqlx::query_scalar(
        "select data_type::text from information_schema.columns
         where table_name = 'event' and column_name = 'starts_at'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(column_type, "timestamp with time zone");
}

// AC-7
#[tokio::test]
async fn an_event_with_no_price_reads_back_as_unknown() {
    let (_db, pool) = migrated_db().await;
    let id = add_event(&pool, "Family Bison Hike").await;

    let (status, min, max): (String, Option<i64>, Option<i64>) =
        sqlx::query_as("select price_status, price_min, price_max from event where id = $1")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();

    assert_eq!(status, "unknown");
    assert_eq!(min, None);
    assert_eq!(max, None);
}

// AC-7 (staging rows follow the same rule)
#[tokio::test]
async fn a_staging_row_with_no_price_reads_back_as_unknown() {
    let (_db, pool) = migrated_db().await;
    add_source(&pool, "rec-parks").await;

    let (status, min, max): (String, Option<i64>, Option<i64>) = sqlx::query_as(
        "insert into staging_event (source_id, source_event_id, title)
         values ('rec-parks', '4417', 'Family Bison Hike')
         returning price_status, price_min, price_max",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(status, "unknown");
    assert_eq!(min, None);
    assert_eq!(max, None);
}

// AC-8
#[tokio::test]
async fn a_price_in_cents_reads_back_as_the_same_whole_number() {
    let (_db, pool) = migrated_db().await;

    let id: sqlx::types::Uuid = sqlx::query_scalar(
        "insert into event (title, starts_at, ends_at, price_min, price_status)
         values ('Zoo Lights', '2027-01-09T18:00:00-05:00', '2027-01-09T21:00:00-05:00', 1050, 'paid')
         returning id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let price_min: i64 = sqlx::query_scalar("select price_min from event where id = $1")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(price_min, 1050);

    for column in ["price_min", "price_max"] {
        let column_type: String = sqlx::query_scalar(
            "select data_type::text from information_schema.columns
             where table_name = 'event' and column_name = $1",
        )
        .bind(column)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(column_type, "bigint", "{column} holds whole cents");
    }
}

// AC-9
#[tokio::test]
async fn a_new_staging_row_starts_pending_with_no_rejections() {
    let (_db, pool) = migrated_db().await;
    add_source(&pool, "rec-parks").await;

    let (status, rejections): (String, serde_json::Value) = sqlx::query_as(
        "insert into staging_event (source_id, source_event_id, title)
         values ('rec-parks', '4417', 'Family Bison Hike')
         returning status, rejections",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(status, "pending");
    assert_eq!(rejections, serde_json::json!([]));
}

// AC-10
#[tokio::test]
async fn status_fields_refuse_values_outside_their_list() {
    let (_db, pool) = migrated_db().await;
    add_source(&pool, "rec-parks").await;

    let bad_terms = sqlx::query(
        "insert into source (id, name, base_url, terms_status)
         values ('maybe-source', 'Maybe', 'https://example.org/', 'maybe')",
    )
    .execute(&pool)
    .await
    .expect_err("terms_status maybe is refused");
    assert_eq!(sql_state(&bad_terms), CHECK_VIOLATION);

    let bad_price = sqlx::query(
        "insert into event (title, starts_at, ends_at, price_status)
         values ('Zoo Lights', '2027-01-09T18:00:00-05:00', '2027-01-09T21:00:00-05:00', 'cheap')",
    )
    .execute(&pool)
    .await
    .expect_err("price_status cheap is refused");
    assert_eq!(sql_state(&bad_price), CHECK_VIOLATION);

    let bad_status = sqlx::query(
        "insert into staging_event (source_id, source_event_id, title, status)
         values ('rec-parks', '4417', 'Family Bison Hike', 'done')",
    )
    .execute(&pool)
    .await
    .expect_err("staging status done is refused");
    assert_eq!(sql_state(&bad_status), CHECK_VIOLATION);

    for ok in ["ok", "needs_permission", "off"] {
        sqlx::query(
            "insert into source (id, name, base_url, terms_status) values ($1, $1, 'https://example.org/', $1)",
        )
        .bind(ok)
        .execute(&pool)
        .await
        .unwrap_or_else(|e| panic!("terms_status {ok} is allowed: {e}"));
    }
    for ok in ["pending", "promoted", "rejected"] {
        sqlx::query(
            "insert into staging_event (source_id, source_event_id, status) values ('rec-parks', $1, $1)",
        )
        .bind(ok)
        .execute(&pool)
        .await
        .unwrap_or_else(|e| panic!("staging status {ok} is allowed: {e}"));
    }
}

// AC-1 (QA gap 1): the migration itself turns PostGIS on, not the container image.
#[tokio::test]
async fn migrations_turn_postgis_on_in_a_database_without_it() {
    let (_db, pool) = empty_db().await;
    for drop in [
        "drop extension if exists postgis_tiger_geocoder cascade",
        "drop extension if exists postgis_topology cascade",
        "drop extension if exists postgis cascade",
    ] {
        sqlx::query(drop).execute(&pool).await.unwrap();
    }

    scraper::db::migrate(&pool).await.expect("migrations run");

    let postgis: Option<String> =
        sqlx::query_scalar("select extversion from pg_extension where extname = 'postgis'")
            .fetch_optional(&pool)
            .await
            .unwrap();
    assert!(postgis.is_some(), "the migration turns postgis on");
}

// AC-8 (QA gap 2): staging prices are whole cents too.
#[tokio::test]
async fn staging_prices_are_whole_cents() {
    let (_db, pool) = migrated_db().await;
    add_source(&pool, "rec-parks").await;

    let price_min: i64 = sqlx::query_scalar(
        "insert into staging_event (source_id, source_event_id, price_min, price_max)
         values ('rec-parks', '4417', 1050, 2500) returning price_min",
    )
    .fetch_one(&pool)
    .await
    .unwrap();

    assert_eq!(price_min, 1050);
    for column in ["price_min", "price_max"] {
        let column_type: String = sqlx::query_scalar(
            "select data_type::text from information_schema.columns
             where table_name = 'staging_event' and column_name = $1",
        )
        .bind(column)
        .fetch_one(&pool)
        .await
        .unwrap();
        assert_eq!(column_type, "bigint", "staging {column} holds whole cents");
    }
}

// NFR-1 (QA gap 3): no time column loses its time zone.
#[tokio::test]
async fn every_time_column_keeps_its_time_zone() {
    let (_db, pool) = migrated_db().await;

    let without_zone: Vec<String> = sqlx::query_scalar(
        "select (table_name || '.' || column_name)::text from information_schema.columns
         where table_schema = 'public' and data_type = 'timestamp without time zone'",
    )
    .fetch_all(&pool)
    .await
    .unwrap();

    assert!(
        without_zone.is_empty(),
        "stored without a time zone: {without_zone:?}"
    );
}

// AC-10 (QA gap 4): every listed field refuses values outside its list.
#[tokio::test]
async fn every_listed_field_refuses_values_outside_its_list() {
    let (_db, pool) = migrated_db().await;
    add_source(&pool, "rec-parks").await;
    let bad_rows = [
        (
            "staging price_status",
            "insert into staging_event (source_id, source_event_id, price_status)
             values ('rec-parks', '1', 'cheap')",
        ),
        (
            "staging age_rule",
            "insert into staging_event (source_id, source_event_id, age_rule)
             values ('rec-parks', '2', 'teens')",
        ),
        (
            "staging indoor_outdoor",
            "insert into staging_event (source_id, source_event_id, indoor_outdoor)
             values ('rec-parks', '3', 'sideways')",
        ),
        (
            "event age_rule",
            "insert into event (title, starts_at, ends_at, age_rule)
             values ('x', now(), now() + interval '1 hour', 'teens')",
        ),
        (
            "event indoor_outdoor",
            "insert into event (title, starts_at, ends_at, indoor_outdoor)
             values ('x', now(), now() + interval '1 hour', 'sideways')",
        ),
        (
            "event venue_kind",
            "insert into event (title, starts_at, ends_at, venue_kind)
             values ('x', now(), now() + interval '1 hour', 'castle')",
        ),
        (
            "event audiences",
            "insert into event (title, starts_at, ends_at, audiences)
             values ('x', now(), now() + interval '1 hour', array['family', 'teens'])",
        ),
        (
            "venue kind",
            "insert into venue (name, kind) values ('x', 'castle')",
        ),
        (
            "venue status",
            "insert into venue (name, status) values ('x', 'haunted')",
        ),
    ];

    for (field, sql) in bad_rows {
        let err = sqlx::query(sql)
            .execute(&pool)
            .await
            .expect_err(&format!("{field} refuses an unlisted value"));
        assert_eq!(sql_state(&err), CHECK_VIOLATION, "{field}");
    }
}

// AC-9 (QA gap 5): a staging row keeps its rejection reasons as a list.
#[tokio::test]
async fn a_staging_row_keeps_its_rejection_reasons_as_a_list() {
    let (_db, pool) = migrated_db().await;
    add_source(&pool, "rec-parks").await;
    let reasons = serde_json::json!([{"missing_field": "title"}, "already_over"]);

    let stored: serde_json::Value = sqlx::query_scalar(
        "insert into staging_event (source_id, source_event_id, status, rejections)
         values ('rec-parks', '4417', 'rejected', $1) returning rejections",
    )
    .bind(&reasons)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(stored, reasons);

    let err = sqlx::query(
        r#"insert into staging_event (source_id, source_event_id, rejections)
           values ('rec-parks', '4418', '{"reason": "already_over"}')"#,
    )
    .execute(&pool)
    .await
    .expect_err("rejections must be a list, not an object");
    assert_eq!(sql_state(&err), CHECK_VIOLATION);
}

// FR-2 (QA finding 1): a staging row needs its source's event id, since every live link has one.
#[tokio::test]
async fn a_staging_row_needs_its_source_event_id() {
    let (_db, pool) = migrated_db().await;
    add_source(&pool, "rec-parks").await;

    let err = sqlx::query(
        "insert into staging_event (source_id, title) values ('rec-parks', 'Family Bison Hike')",
    )
    .execute(&pool)
    .await
    .expect_err("a staging row with no source_event_id is refused");

    assert_eq!(sql_state(&err), NOT_NULL_VIOLATION);
}

// FR-2 (QA finding 2): a live event always has an end time; date-only events end at 23:59 Eastern.
#[tokio::test]
async fn a_live_event_needs_an_end_time() {
    let (_db, pool) = migrated_db().await;

    let err = sqlx::query(
        "insert into event (title, starts_at) values ('Family Bison Hike', '2027-01-09T10:00:00-05:00')",
    )
    .execute(&pool)
    .await
    .expect_err("an event with no ends_at is refused");

    assert_eq!(sql_state(&err), NOT_NULL_VIOLATION);
}

// AC-10 (QA round 2, optional gap): every value the spec lists is accepted.
#[tokio::test]
async fn every_listed_value_is_accepted() {
    let (_db, pool) = migrated_db().await;
    add_source(&pool, "rec-parks").await;
    let good_rows = [
        "insert into staging_event (source_id, source_event_id, price_status, age_rule, indoor_outdoor)
         values ('rec-parks', '1', 'free', 'all_ages', 'indoor'),
                ('rec-parks', '2', 'paid', 'family', 'outdoor'),
                ('rec-parks', '3', 'unknown', 'adults_21', 'both'),
                ('rec-parks', '4', 'unknown', 'all_ages', 'unknown')",
        "insert into event (title, starts_at, ends_at, price_status, age_rule, indoor_outdoor, venue_kind, audiences)
         values ('a', now(), now() + interval '1 hour', 'free', 'all_ages', 'indoor', 'public',
                 array['family', 'date_night', 'adults_social']),
                ('b', now(), now() + interval '1 hour', 'paid', 'family', 'outdoor', 'private_address', '{}'),
                ('c', now(), now() + interval '1 hour', 'unknown', 'adults_21', 'both', null, '{}'),
                ('d', now(), now() + interval '1 hour', 'unknown', 'all_ages', 'unknown', null, '{}')",
        "insert into venue (name, kind, status, indoor_outdoor)
         values ('a', 'park', 'open', 'indoor'),
                ('b', 'restaurant', 'coming_soon', 'outdoor'),
                ('c', 'venue', 'closed', 'both'),
                ('d', 'venue', 'open', 'unknown')",
    ];

    for sql in good_rows {
        sqlx::query(sql)
            .execute(&pool)
            .await
            .unwrap_or_else(|e| panic!("listed values are accepted: {e}\n{sql}"));
    }
}
