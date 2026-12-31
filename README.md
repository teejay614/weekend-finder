# Weekend finder

A personal app that answers one question each week: what should our household do this weekend?

Columbus, Ohio is the first and, for now, only city. The name is general so other places, like a town the family is visiting, can be added later through a spec change.

It builds a weather-aware feed of free and paid family events, outdoor picks for nice days, and date-night ideas from new restaurant openings. Every card shows where the listing came from and links to it.

## Status

Setting up. The first plan, a Rust data pipeline and weekend feed API, is in [`docs/superpowers/plans/`](docs/superpowers/plans/2026-12-30-data-pipeline-and-feed-api.md). The full design is in [`docs/spec.md`](docs/spec.md).

## How it's built: four AI agents and one customer

The app is built by four Claude Code agents working the way a small product team does. Each one has its own instructions file, so you can see exactly how it is set up:

| Agent | File | Job |
|---|---|---|
| Product | [`.claude/agents/product.md`](.claude/agents/product.md) | Writes a PRD for each feature in [`docs/prd/`](docs/prd/) and Given/When/Then acceptance criteria on each task's Issue; keeps the app in scope |
| Designer | [`.claude/agents/designer.md`](.claude/agents/designer.md) | Designs the flows and screens in [`docs/design/`](docs/design/), phone first, holds every screen to WCAG 2.2 AA, and reviews front-end pull requests for design and accessibility |
| Developer | [`.claude/agents/developer.md`](.claude/agents/developer.md) | Builds each task test first: failing test, code to pass it, refactor |
| QA | [`.claude/agents/qa.md`](.claude/agents/qa.md) | Reviews each pull request's code and tests against the PRD and criteria, and reports gaps in test coverage |

The repo owner is the customer: they approve each PRD and each task's criteria before work starts, and merge each pull request. No agent merges.

Two guards keep the roles honest:

- **CI role guard** ([`scripts/check-agent-roles.sh`](scripts/check-agent-roles.sh)): every agent commit carries an `Agent-Role:` trailer, and CI fails the pull request if, say, an agent changes the agent rules or CI, or a developer commit adds an ignored test. The guard runs from `main`, so a pull request can't loosen it.
- **Edit hooks** ([`scripts/hooks/guard-paths.sh`](scripts/hooks/guard-paths.sh)): each agent's Claude Code session blocks edits to files outside its role before they happen.

Shared rules for all four agents are in [`CLAUDE.md`](CLAUDE.md).

## Stack

Rust (Axum, sqlx, Postgres with PostGIS) for the API and scraper, Next.js as an installable web app for iPhone, Android and desktop, Playwright for end-to-end tests, and GitHub Actions for CI and the scraper schedule.

## Data and privacy

This repo holds code, tests, recorded sample responses and a made-up sample household only. Real accounts, the home area, been-there history, favorites and keys live in the hosted database and secrets, never here.

The app collects only from sources whose terms allow it, keeps short facts and a link back, and never copies descriptions or photos.
