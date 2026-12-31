# Columbus weekend finder build plan 1

Approved by the customer on 2026-12-30.

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** a Rust backend that collects two sources into staging, promotes clean events, and serves a weather-aware weekend feed over an OpenAPI-described API, all behind a CI test gate.

**Architecture:** a Cargo workspace with three crates. `core` holds pure types and rules (staging checks, duplicates, weather, view windows), `scraper` turns sources into staging rows, and `api` serves the feed from Postgres. Every rule lives in `core` so it is unit-tested without a database.

**Tech stack:** Rust stable, Axum, sqlx with Postgres 16 and PostGIS, utoipa, reqwest, chrono and chrono-tz, strsim, wiremock, testcontainers, GitHub Actions, Schemathesis. Pin each crate to its current release when Task 1 runs.

**Spec:** [docs/spec.md](../../spec.md), approved Dec 30, 2026. Executors read both.

**Plan order:** the spec covers several subsystems, so it splits into five plans, each working software on its own:

1. Data pipeline and feed API (this plan)
2. Web app: installable Next.js feed, cards and chips
3. Accounts, been-there history, favorites and Ended
4. Trust checks, confidence levels and the rest of the sources
5. Validator agent, planted-bug evals, weekly nudges; Slack bots later

This plan was first written as a doc before the repo existed; this file is the repo copy.

## How the agents build each task

Every task runs through the build agents and two approvals from you. You are the customer: the app is for your own outings, so the Product bot writes requirements from your needs and feedback, and your two approvals are customer acceptance. The scraper and the QA validator are separate: they run the live app, not build it.

Changed by the customer on 2026-12-30: the Developer bot now writes the tests as well as the code (test first), a QA bot reviews both, and the Product bot writes a PRD for each feature.

Changed by the customer on 2026-12-31: a Designer bot now owns flows, screen designs and accessibility (WCAG 2.2 AA), so the Product bot no longer designs. Plan 1 has no screens, so the Designer bot's first work is in plan 2.

1. **Product bot:** writes the feature's PRD in `docs/prd/`, then turns each task into acceptance criteria in Given/When/Then form, traced to PRD requirement IDs. For screen tasks in plan 2, the **Designer bot** first writes a design note in `docs/design/`, and its `UX-` checks join the criteria. It posts the criteria on the task's GitHub Issue.
2. **You approve the PRD and the criteria** before any test is written.
3. **Developer bot:** builds the task test first. It writes the failing tests from the approved criteria (each task's Steps 1 and 2) and commits them first, then writes the code until they pass (Steps 3 and 4).
4. **QA bot reviews** the pull request, the code and the tests, using only the PRD, the criteria, the spec, the tests and the diff, never the developer bot's reasoning. It reports whether the change meets the PRD and lists gaps in test coverage, which the developer closes with new tests.
5. **You approve the merge** in GitHub. No bot merges.

**Standards and ownership:** all the bots follow good software design and AI agent design practice: small focused changes, tests first, clear interfaces, no secrets in code, and each agent limited to the tools its role needs. Together they own the tech stack choices within the approved spec, and any change to the stack is proposed to you on an Issue first.

**Scope guard:** the Product bot keeps the app to its purpose, finding things to do around Columbus. When a request falls outside it, like asking the app to help find a car to buy, the Product bot says so, explains why it doesn’t fit, and writes no criteria for it unless you change the spec.

Each bot is its own agent session with its own instructions file in `.claude/agents/` (product.md, designer.md, developer.md, qa.md), so the repo shows exactly how each one is set up. (The approved doc said `agents/`; `.claude/agents/` is the folder Claude Code loads agents from.)

## Global constraints

- Times are stored in UTC and shown in America/New_York.
- Every event row has source_id and source_url; no card without a source name and link.
- A row reaches live tables only if it passes all staging checks; a failed row stays in staging with its reason.
- Only sources whose terms_status is `ok` are collected.
- A missing price becomes Unknown, never Free.
- Store short facts and links only, never copied descriptions or photos.
- Weather requests send a User-Agent with a contact address, from the `NWS_USER_AGENT` secret.
- Feed requests to a source run one at a time, at least 10 seconds apart.
- Household data, home area and keys never go in the repo; tests use made-up data and recorded responses, never live sites.
- Public repo on your personal GitHub.

## Review focus

1. **Clock change:** on Sunday Mar 14, 2027 clocks jump from 2 to 3 AM. Weekend windows and event times must stay right in Eastern time. Test in Task 8.
2. **Date-only events:** a source gives a day but no time. The event counts as all day (00:00 to 23:59 Eastern), not rejected and not shifted to the day before. Test in Task 7.
3. **A source changes shape:** fields go missing or renamed. Those rows are rejected with a reason and the rest of the run carries on. Test in Task 7.
4. **Weather service down:** a 503 or timeout keeps the last good forecast and marks it stale; outdoor picks stay in the feed with a “forecast unavailable” note. Test in Task 6.
5. **Nothing this weekend:** an empty database returns 200 with empty sections, not an error. Test in Task 8.

## File structure

```
Cargo.toml                      workspace
crates/core/src/
  types.rs                      Source, StagingEvent, Event, ForecastPeriod, View
  checks.rs                     staging checks, Rejection
  dedupe.rs                     duplicate matching
  weather.rs                    good-weather rule
  window.rs                     view date windows in Eastern time
  feed.rs                       pick rules for this plan's subset
crates/scraper/src/
  main.rs                       CLI: scraper run --source <id> [--dry-run]
  sources/nws.rs                Weather Service client
  sources/tribe.rs              Events Calendar feed parser (Rec and Parks)
  promote.rs                    staging to live
crates/scraper/sources/rec-parks.toml   source config
crates/api/src/
  main.rs, routes/health.rs, routes/feed.rs, openapi.rs
migrations/                     sqlx migrations
tests/fixtures/                 recorded responses
.github/workflows/ci.yml, scrape.yml
```

## Tasks 1 to 5

### Task 1: Workspace, health route and CI gate

**Files:** create `Cargo.toml`, `crates/{core,scraper,api}/Cargo.toml`, `crates/api/src/main.rs`, `crates/api/src/routes/health.rs`, `.github/workflows/ci.yml`, `rust-toolchain.toml`, `docs/superpowers/plans/2026-12-30-data-pipeline-and-feed-api.md`.

**Produces:** `api::app() -> axum::Router`, used by every later API test.

Built note (Issue #2): the `crates/core` package is named `weekend-core`, because a package named `core` would shadow Rust's built-in `core` crate wherever it is a dependency. Commands below use `-p weekend-core`.

The repo setup commit already added the agent files in `.claude/agents/`, `CLAUDE.md`, and the role guard in `ci.yml`. Task 1 adds the Rust workspace and the health route; its CI step adds nothing new beyond confirming the Rust job runs green.

- [ ] **Step 1: Write the failing test** `health_returns_ok` in `crates/api/tests/health.rs`: `GET /health` on `app()` returns 200 and the JSON body `{"status":"ok"}`.
- [ ] **Step 2: Run** `cargo test -p api health_returns_ok`. Expected: FAIL, `app` not found.
- [ ] **Step 3: Implement** `pub fn app() -> Router` with the `/health` route.
- [ ] **Step 4: Run** the test. Expected: PASS.
- [ ] **Step 5: CI:** `ci.yml` runs on every PR: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --workspace`, plus a check that fails when a commit by the developer bot changes any test file. Push a branch and see the run go green.
- [ ] **Step 6: Commit** `add workspace, health route and CI gate`.

### Task 2: Database schema

**Files:** create `migrations/0001_init.sql`, `crates/scraper/tests/schema.rs`.

**Produces:** tables `source`, `venue`, `staging_event` (raw columns plus `status` in pending, promoted, rejected and `rejections jsonb`), `event`, `event_source` (event_id, source_id, source_event_id, source_url), `forecast`, with the columns the spec’s data model lists. Unique on `event_source(source_id, source_event_id)`.

- [ ] **Step 1: Write the failing tests** with testcontainers Postgres 16 plus PostGIS: `migrations_apply` (sqlx migrate runs clean) and `event_source_unique_per_source` (a second insert of the same source_id and source_event_id fails with a unique violation).
- [ ] **Step 2: Run** `cargo test -p scraper --test schema`. Expected: FAIL.
- [ ] **Step 3: Write** `0001_init.sql`; times are `timestamptz`, prices are integer cents.
- [ ] **Step 4: Run** the tests. Expected: PASS.
- [ ] **Step 5: Commit** `add initial schema`.

### Task 3: Staging checks

**Files:** create `crates/core/src/types.rs`, `crates/core/src/checks.rs`, `crates/core/tests/checks.rs`.

**Produces:**

- `pub struct StagingEvent { source_id, source_event_id, source_url: Option<String>, title: Option<String>, starts_at: Option<DateTime<Utc>>, ends_at: Option<DateTime<Utc>>, all_day: bool, venue_name: Option<String>, lat: Option<f64>, lng: Option<f64>, price_min_cents: Option<i64>, price_max_cents: Option<i64>, price_status: PriceStatus, age_rule: AgeRule, tags: Vec<String>, indoor_outdoor: IndoorOutdoor }`
- `pub enum Rejection { MissingField(&'static str), SourceNotAllowed, EndsBeforeStart, AlreadyOver, PriceRangeInverted, FreeWithPrice, AdultsWithFamilyTag, NotHttps(&'static str), OutsideArea }`
- `pub fn check(row: &StagingEvent, source: &Source, now: DateTime<Utc>) -> Result<(), Vec<Rejection>>`, returning every failure, not just the first.
- `pub struct Source { id: String, name: String, base_url: Url, terms_status: TermsStatus, attribution_text: String }` and `pub enum TermsStatus { Ok, NeedsPermission, Off }`
- `pub struct Event { id: Uuid, title: String, starts_at, ends_at: DateTime<Utc>, all_day: bool, venue_name: String, lat: f64, lng: f64, price_min_cents, price_max_cents: Option<i64>, price_status: PriceStatus, age_rule: AgeRule, tags: Vec<String>, indoor_outdoor: IndoorOutdoor, sources: Vec<EventSourceRef> }` with `EventSourceRef { source_name: String, source_url: String }`, read by Task 8

- [ ] **Step 1: Write the failing tests**, one per rule: missing title gives `MissingField("title")`; a source with terms_status `NeedsPermission` gives `SourceNotAllowed`; ends 1 minute before start gives `EndsBeforeStart`; ended yesterday gives `AlreadyOver`; min 2500 and max 1000 cents gives `PriceRangeInverted`; Free with min 2500 gives `FreeWithPrice`; `Adults21` with tag “family” gives `AdultsWithFamilyTag`; an `http://` source_url gives `NotHttps("source_url")`; lat 41.5, lng -81.7 (Cleveland) gives `OutsideArea`; a clean Columbus row at lat 39.96, lng -83.00 returns `Ok`; a row with three faults returns all three.
- [ ] **Step 2: Run** `cargo test -p weekend-core --test checks`. Expected: FAIL.
- [ ] **Step 3: Implement** `check`. The area box is lat 39.5 to 40.7, lng -83.7 to -82.3 (Franklin County and the next ring of counties; my call). A missing price never becomes Free. Link reachability waits for plan 4.
- [ ] **Step 4: Run** the tests. Expected: PASS.
- [ ] **Step 5: Commit** `add staging checks`.

### Task 4: Duplicate matching

**Files:** create `crates/core/src/dedupe.rs`, `crates/core/tests/dedupe.rs`.

**Produces:** `pub fn same_event(a: &StagingEvent, b: &StagingEvent) -> bool`.

- [ ] **Step 1: Write the failing tests:** “Family Bison Hike” and “family bison hike!” at the same venue, starts 15 minutes apart, are the same; the same pair 45 minutes apart is not; the same title at two venues is not; “Jazz Night” and “Trivia Night” at one venue and time are not.
- [ ] **Step 2: Run** `cargo test -p weekend-core --test dedupe`. Expected: FAIL.
- [ ] **Step 3: Implement:** lowercase, strip punctuation, Jaro-Winkler from strsim at 0.92 or above; same venue name after the same normalizing; starts within 30 minutes.
- [ ] **Step 4: Run** the tests. Expected: PASS.
- [ ] **Step 5: Commit** `add duplicate matching`.

### Task 5: Promotion from staging

**Files:** create `crates/scraper/src/promote.rs`, `crates/scraper/tests/promote.rs`.

**Consumes:** `check`, `same_event`. **Produces:** `pub async fn promote(pool: &PgPool, now: DateTime<Utc>) -> sqlx::Result<PromoteReport>` with `PromoteReport { promoted: u32, rejected: u32, merged: u32 }`.

- [ ] **Step 1: Write the failing tests** on a test database: a clean row becomes one `event` and one `event_source` and is marked promoted; a faulty row stays in staging as rejected with its reasons in `rejections`; two matching rows from two sources become one `event` with two `event_source` rows and `merged: 1`; running `promote` twice gives the same tables (no new events the second time).
- [ ] **Step 2: Run** `cargo test -p scraper --test promote`. Expected: FAIL.
- [ ] **Step 3: Implement** `promote` in one transaction per run, pending rows only.
- [ ] **Step 4: Run** the tests. Expected: PASS.
- [ ] **Step 5: Commit** `add promotion from staging`.

## Tasks 6 to 10

### Task 6: Weather forecast

**Files:** create `crates/core/src/weather.rs`, `crates/scraper/src/sources/nws.rs`, `migrations/0002_forecast_stale.sql` (adds `stale boolean not null default false` to `forecast`), `tests/fixtures/nws/points.json`, `tests/fixtures/nws/forecast.json`, `crates/scraper/tests/nws.rs`.

**Produces:** `pub struct ForecastPeriod { starts_at, ends_at: DateTime<Utc>, is_daytime: bool, rain_chance: u8, temp_f: i16, summary: String }`; `pub fn good_weather(p: &ForecastPeriod) -> bool`; `pub async fn refresh_forecast(pool: &PgPool, http: &reqwest::Client, base: &Url, lat: f64, lng: f64) -> Result<RefreshOutcome, NwsError>` with `RefreshOutcome { Updated(usize), KeptStale }`.

- [ ] **Step 1: Write the failing tests:** `good_weather` is true at 20% rain and 60 °F, false at 30% and 60 °F, false at 10% and 44 °F, true at 10% and 90 °F, false at 10% and 91 °F. With wiremock serving the fixtures, `refresh_forecast` follows `/points` to the forecast URL, stores 14 periods and sends the `User-Agent` header. When the forecast URL returns 503, the earlier rows stay, are marked stale, and the result is `KeptStale`.
- [ ] **Step 2: Run** `cargo test -p weekend-core weather` and `cargo test -p scraper --test nws`. Expected: FAIL.
- [ ] **Step 3: Implement** both. The User-Agent comes from `NWS_USER_AGENT`; the thresholds are rain under 30% and 45 to 90 °F.
- [ ] **Step 4: Run** the tests. Expected: PASS.
- [ ] **Step 5: Commit** `add weather forecast`.

### Task 7: Rec and Parks events feed

**Files:** create `crates/scraper/src/sources/tribe.rs`, `crates/scraper/sources/rec-parks.toml`, `tests/fixtures/rec-parks/page1.json`, `page2.json`, `crates/scraper/tests/tribe.rs`.

**Produces:** `pub fn parse_tribe_page(json: &str, source_id: &str) -> TribePage` with `TribePage { events: Vec<Result<StagingEvent, ParseError>>, next: Option<Url> }`; `pub async fn fetch_all(http: &reqwest::Client, start: &Url, delay: Duration) -> Result<Vec<String>, FetchError>`. The config holds id `rec-parks`, name “Columbus Rec and Parks”, base_url, terms_status `ok`, attribution_text, schedule `daily`.

- [ ] **Step 1: Write the failing tests** against the fixtures: the event count matches the fixture; a date-only event on Jan 9, 2027 becomes 05:00Z Jan 9 to 04:59Z Jan 10 with `all_day: true`; an event missing its start date is an `Err` naming the field while the rest still parse; cost “Free” gives Free, “$10” gives Paid at 1000 cents, empty gives Unknown; `fetch_all` follows `next` across both pages and waits `delay` between requests (tested with a 0-second delay and a request counter).
- [ ] **Step 2: Run** `cargo test -p scraper --test tribe`. Expected: FAIL.
- [ ] **Step 3: Implement.** Use the feed’s UTC start and end fields when present; otherwise read the local fields in America/New_York. Keep only title, times, venue, coordinates, cost, categories and the event’s URL; no descriptions or images. Production delay is 10 seconds.
- [ ] **Step 4: Run** the tests. Expected: PASS.
- [ ] **Step 5: Commit** `add Rec and Parks feed`.

### Task 8: Weekend feed endpoint

**Files:** create `crates/core/src/window.rs`, `crates/core/src/feed.rs`, `crates/api/src/routes/feed.rs`, `crates/core/tests/window.rs`, `crates/api/tests/feed.rs`.

**Consumes:** `good_weather`, `ForecastPeriod`, `app()`. **Produces:** `pub enum View { Today, ThisWeekend, NextWeekend }`; `pub fn view_window(view: View, now: DateTime<Utc>) -> (DateTime<Utc>, DateTime<Utc>)`; `pub fn build_feed(events: &[Event], forecast: &[ForecastPeriod], view: View, now: DateTime<Utc>) -> Feed` with `Feed { view, generated_at, sections: Sections { get_outside: Vec<Card>, events: Vec<Card> } }` and `Card { event_id, title, starts_at, ends_at, venue_name, price_label, source_name, source_url, reason, note: Option<String> }`; route `GET /feed?view=today|weekend|next_weekend`.

- [ ] **Step 1: Write the failing tests.** Windows: at Thu Dec 31, 2026 3 PM Eastern, This weekend is 05:00Z Jan 2 to 05:00Z Jan 4 and Next weekend is 05:00Z Jan 9 to 05:00Z Jan 11; at Fri Mar 12, 2027 noon Eastern, This weekend is 05:00Z Mar 13 to 04:00Z Mar 15 (the clock change). Feed: an event that ended an hour ago is left out; an outdoor hike on a Saturday with 80% rain sits last in get_outside with note “Rain likely”; with a stale forecast the hike stays with note “Forecast unavailable”; every card has source_name and source_url; an empty database gives 200 with both sections empty; `view=someday` gives 400.
- [ ] **Step 2: Run** `cargo test -p weekend-core --test window` and `cargo test -p api --test feed`. Expected: FAIL.
- [ ] **Step 3: Implement.** On a Saturday or Sunday, This weekend runs from now to Monday 00:00 Eastern. Other sections from the spec arrive in plans 2 to 4. price_label is “Free”, “$10”, “$10 to $25” or “Unknown”. A card with several sources shows the first by source name, and plan 2 shows the rest.
- [ ] **Step 4: Run** the tests. Expected: PASS.
- [ ] **Step 5: Commit** `add weekend feed endpoint`.

### Task 9: OpenAPI contract

**Files:** create `crates/api/src/openapi.rs`, `crates/api/tests/openapi.rs`; modify `.github/workflows/ci.yml`.

**Produces:** `GET /openapi.json`, generated by utoipa from the health and feed routes. This file is the validator’s contract in plan 5.

- [ ] **Step 1: Write the failing test** `openapi_lists_routes`: the document has paths `/health` and `/feed`, and `/feed`’s `view` parameter lists today, weekend and next_weekend.
- [ ] **Step 2: Run** `cargo test -p api --test openapi`. Expected: FAIL.
- [ ] **Step 3: Implement** the derive and the route.
- [ ] **Step 4: Run** the test. Expected: PASS.
- [ ] **Step 5: CI:** a job starts Postgres and the API with fixture data, then runs `schemathesis run http://localhost:8080/openapi.json --checks all`. Expected: no failures.
- [ ] **Step 6: Commit** `add OpenAPI contract and Schemathesis`.

### Task 10: Scheduled scraper run

**Files:** create `crates/scraper/src/main.rs`, `crates/scraper/tests/cli.rs`, `.github/workflows/scrape.yml`.

**Consumes:** `fetch_all`, `parse_tribe_page`, `promote`, `refresh_forecast`. **Produces:** the CLI `scraper run --source <id> [--dry-run]` and `scraper weather`.

- [ ] **Step 1: Write the failing test** with assert_cmd: `scraper run --source rec-parks --dry-run --fixtures tests/fixtures/rec-parks` prints `fetched 2 pages, staged N, rejected 1` (N from the fixtures) and writes nothing; an unknown source id exits 2 with “unknown source”.
- [ ] **Step 2: Run** `cargo test -p scraper --test cli`. Expected: FAIL.
- [ ] **Step 3: Implement** the CLI. A real run stages, promotes and prints the same report plus promoted and merged counts.
- [ ] **Step 4: Run** the test. Expected: PASS.
- [ ] **Step 5: Schedule:** `scrape.yml` runs `scraper run --source rec-parks` daily at 10:00 UTC and `scraper weather` every 3 hours, using the `DATABASE_URL` and `NWS_USER_AGENT` secrets, plus a manual run button. Run it once by hand against a test database and check the report in the log.
- [ ] **Step 6: Commit** `add scheduled scraper run`.

