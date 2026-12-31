# Weekend finder

A personal app that answers one question each week: what should our household do this weekend?

Columbus, Ohio is the first and, for now, only city. The name is general so other places, like a town the family is visiting, can be added later through a spec change.

It builds a weather-aware feed of free and paid family events, outdoor picks for nice days, and date-night ideas from new restaurant openings. Every card shows where the listing came from and links to it.

## Status

Setting up. The first plan, a Rust data pipeline and weekend feed API, is in [`docs/superpowers/plans/`](docs/superpowers/plans/2026-12-30-data-pipeline-and-feed-api.md). The full design is in [`docs/spec.md`](docs/spec.md).

## How it's built: three AI agents and one customer

The code is written by three Claude Code agents working the way a "three amigos" team does. Each one has its own instructions file, so you can see exactly how it is set up:

| Agent | File | Job |
|---|---|---|
| Product (and designer) | [`.claude/agents/product.md`](.claude/agents/product.md) | Writes Given/When/Then acceptance criteria on each task's Issue, designs screens, keeps the app in scope |
| Tester | [`.claude/agents/tester.md`](.claude/agents/tester.md) | Writes failing tests from the approved criteria first, then reviews the pull request |
| Developer | [`.claude/agents/developer.md`](.claude/agents/developer.md) | Writes code until the tests pass, and never touches a test |

The repo owner is the customer: they approve each task's criteria before testing starts and merge each pull request. No agent merges.

Two guards keep the roles honest:

- **CI role guard** ([`scripts/check-agent-roles.sh`](scripts/check-agent-roles.sh)): every agent commit carries an `Agent-Role:` trailer, and CI fails the pull request if, say, a developer commit changes a test file or adds an ignored test. The guard runs from `main`, so a pull request can't loosen it.
- **Edit hooks** ([`scripts/hooks/guard-paths.sh`](scripts/hooks/guard-paths.sh)): each agent's Claude Code session blocks edits to files outside its role before they happen.

Shared rules for all three agents are in [`CLAUDE.md`](CLAUDE.md).

## Stack

Rust (Axum, sqlx, Postgres with PostGIS) for the API and scraper, Next.js as an installable web app for iPhone, Android and desktop, Playwright for end-to-end tests, and GitHub Actions for CI and the scraper schedule.

## Data and privacy

This repo holds code, tests, recorded sample responses and a made-up sample household only. Real accounts, the home area, been-there history, favorites and keys live in the hosted database and secrets, never here.

The app collects only from sources whose terms allow it, keeps short facts and a link back, and never copies descriptions or photos.
