# PRD-001: Data pipeline and weekend feed API

| | |
|---|---|
| Status | Draft, waiting for the customer |
| Owner | Product bot |
| Approver | The customer |
| Spec sections | [Sources](../spec.md#sources), [The feed](../spec.md#the-feed), [Staging checks](../spec.md#staging-checks), [API endpoints](../spec.md#api-endpoints), [Test stack](../spec.md#test-stack) |
| Plan | [Build plan 1](../superpowers/plans/2026-12-30-data-pipeline-and-feed-api.md) |

## Problem

Finding something to do on a weekend around Columbus means checking park calendars, the weather and event sites one by one, and listings often turn up too late to plan around. Before any screen can help, the app needs a backend that collects events from permitted sources, throws out bad or duplicate listings, knows the forecast, and answers one question: what is on today, this weekend and next weekend?

## Users

- **The household** (family, date night, adults and singles): they never call this API directly. They see its answers through the web app in plan 2, so every answer has to be correct enough to show on a card.
- **The web app (plan 2)** and **the validator agent (plan 5)**: they read the feed and the OpenAPI contract.
- **The customer as operator**: runs the scraper, reads why rows were rejected, and trusts CI before merging.

## Goals

- A weekend feed built from real, permitted listings, with weather taken into account.
- Bad data is caught in staging, with a reason, and never reaches the feed.
- Every card can be traced to its source and link.
- The whole backend is covered by tests that run in CI on every pull request.

## Non-goals

- Screens, chips and the installable app (plan 2).
- Accounts, been-there history, favorites and Ended (plan 3).
- Trust scores, confidence levels and sources beyond Rec and Parks and the Weather Service (plan 4).
- The validator agent, weekly nudges and Slack bots (plan 5).
- Feed sections other than Get outside and events; the rest arrive in plans 2 to 4.
- Picking a host and deploying.

## Requirements

| ID | Requirement | Priority | Task |
|---|---|---|---|
| FR-1 | `GET /health` answers 200 with `{"status":"ok"}`, needing no database, keys or env vars. | Must | 1 |
| FR-2 | The database holds sources, venues, staging rows, live events, event-to-source links and forecast periods. One source event is stored once per source. | Must | 2 |
| FR-3 | Every staging row is checked for required fields, an allowed source, sane times, a valid price, a consistent age rule, https links and a place in the Columbus area. All failures are reported, not just the first, and a failed row stays in staging with its reasons. | Must | 3 |
| FR-4 | Listings with nearly the same title, the same venue and starts within 30 minutes are one event, and the kept event lists every source. | Must | 4 |
| FR-5 | Clean staging rows are promoted to live events; running promotion twice adds nothing new. | Must | 5 |
| FR-6 | The app keeps a Weather Service forecast for the home area. Good weather is a daytime rain chance under 30% and a high from 45 to 90 °F. When the service is down, the last good forecast is kept and marked stale. | Must | 6 |
| FR-7 | Columbus Rec and Parks events are collected across every page of its feed. A date-only event is all day in Eastern time. A row with a missing or renamed field is rejected with a reason while the rest of the run carries on. Prices read as Free, Paid with an amount, or Unknown. | Must | 7 |
| FR-8 | `GET /feed?view=today|weekend|next_weekend` returns Get outside and events sections for that view's dates in Eastern time, including across the March clock change. Ended events are left out; outdoor picks on a bad-weather slot sit last with a "Rain likely" note, or "Forecast unavailable" when the forecast is stale. An empty week returns 200 with empty sections, and an unknown view returns 400. | Must | 8 |
| FR-9 | `GET /openapi.json` describes the health and feed routes, and a contract test of the running API against it passes in CI. | Must | 9 |
| FR-10 | `scraper run --source <id> [--dry-run]` and `scraper weather` run from the command line and on a schedule; a dry run writes nothing and an unknown source exits with code 2. | Must | 10 |
| NFR-1 | Times are stored in UTC and shown in America/New_York. | Must | All |
| NFR-2 | A missing price is Unknown, never Free. | Must | 3, 7, 8 |
| NFR-3 | Only sources whose `terms_status` is `ok` are collected, and only short facts and a link are kept, never descriptions or photos. | Must | 3, 7 |
| NFR-4 | Requests to a source run one at a time, at least 10 seconds apart, with a User-Agent. | Must | 6, 7 |
| NFR-5 | No household data, home area or keys are in the repo; tests use the made-up sample household and recorded responses, never live sites. | Must | All |
| NFR-6 | Every pull request runs format, lint (warnings as errors) and the full test suite in CI, and merges only when green. | Must | 1 |

## Success measures

- All ten tasks are merged, each with QA's verdict Ready for the customer and CI green.
- From the recorded Rec and Parks pages, a dry run reports the expected page, staged and rejected counts.
- The feed for a sample weekend returns the expected cards, each with a source name and link, in Eastern time.
- The contract test passes against `/openapi.json`.

## Open questions

- **Default API port:** 8080 is proposed (the usual Fly.io port, and the one plan 1's contract test calls). The customer decides on Issue #2.
- **Hosting:** still open in the spec; not needed until after this plan.
- **License for the repo:** the customer's choice.

## Delivery

| Task | Issue | Requirements |
|---|---|---|
| 1. Workspace, health route and CI gate | #2 | FR-1, NFR-6 |
| 2. Database schema | | FR-2 |
| 3. Staging checks | | FR-3, NFR-2, NFR-3 |
| 4. Duplicate matching | | FR-4 |
| 5. Promotion from staging | | FR-5 |
| 6. Weather forecast | | FR-6, NFR-4 |
| 7. Rec and Parks events feed | | FR-7, NFR-2, NFR-3, NFR-4 |
| 8. Weekend feed endpoint | | FR-8, NFR-1 |
| 9. OpenAPI contract | | FR-9 |
| 10. Scheduled scraper run | | FR-10 |

## Change log

- 2026-12-30: first draft, from the approved spec and plan 1.
