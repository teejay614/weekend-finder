# Weekend finder

A personal, weather-aware feed of things for one household to do this weekend. Columbus, Ohio is the first and only city in the current spec. The customer is the repo owner, and the app is for the owner's own household. The repo is public as a showcase.

- Spec: `docs/spec.md` (read the sections your task touches)
- Current plan: `docs/superpowers/plans/2026-12-30-data-pipeline-and-feed-api.md` (read the task you are on, not the whole plan)
- PRDs: `docs/prd/` (read the one your task's Issue links to)

## How work happens: product, designer, developer, QA

Every task goes through the build agents, each its own session, defined in `.claude/agents/`. Start one with `claude --agent product`, `claude --agent designer`, `claude --agent developer` or `claude --agent qa`. The Designer bot joins only tasks that add or change a screen.

1. **Designer** (screen tasks only) writes the task's design note in `docs/design/` first: the flow, a phone-first layout, every state, the exact words, accessibility notes and `UX-` checks, as a pull request labeled `design`. WCAG 2.2 AA is the floor.
2. **Product** writes the feature's PRD in `docs/prd/` (once per feature, as a pull request labeled `prd`), then writes Given/When/Then acceptance criteria on each task's GitHub Issue, traced to PRD requirement IDs (for a screen task, with the design note's `UX-` checks added as written), and adds the `needs-approval` label.
3. **The customer** merges the PRD and any design note and approves the criteria by adding the `criteria-approved` label. Nothing is tested or built before that label is on the Issue.
4. **Developer** builds the task test first: a failing test for each criterion, committed on its own (`test:`), then the code that passes it, then a refactor while it stays green. It opens the pull request.
5. **QA** reviews the pull request, both the code and the tests, from the PRD, the criteria, the spec, the tests and the diff only. It reports whether the change meets the PRD and lists gaps in test coverage. Developer closes each gap with a new failing test first, and QA reviews again. For a front-end change, **Designer** also reviews it against the design note and the accessibility rules.
6. **The customer** reviews and merges once QA's verdict (and, for a front-end change, the Designer's) is Ready for the customer and CI is green. No agent merges, approves its own work, or pushes to `main`.

One Issue, one branch (`task/<issue-number>-<short-name>`), one pull request.

## Who may change what

Every agent commit ends with a trailer line naming its role, for example `Agent-Role: developer`. CI (`scripts/check-agent-roles.sh`) and each agent's edit hook enforce these rules; they are not suggestions.

| Role | May change |
|---|---|
| product | `docs/` outside `docs/design/` (PRDs in `docs/prd/`) and other Markdown |
| designer | `docs/design/` only (design notes and `system.md`); reviews go on the pull request |
| developer | source code, tests (`tests/`, `*/tests/`, `*_test.rs`, `*.test.ts`, `*.spec.ts`, `e2e/`), recorded fixtures, config, manifests, docs outside `docs/design/` |
| qa | `docs/` outside `docs/design/` and other Markdown (test reports in `docs/qa/`); reviews go on the pull request |
| each bot | its own lessons log, `.claude/lessons/<role>.md`, and no other bot's |
| customer only | `CLAUDE.md`, the rest of `.claude/`, `.github/workflows/`, `.github/dependabot.yml`, `scripts/role-paths.sh`, `scripts/check-agent-roles.sh`, `scripts/hooks/` |

Rust tests live in each crate's `tests/` folder, never in `#[cfg(test)]` modules inside `src/`, so the guard and QA can see them. Never add `#[ignore]`, skip a test, or weaken an assertion to get to green.

If an agent needs a change outside its role, it says so on the Issue or pull request and stops.

## Lessons and dependency updates

Bots don't learn between sessions on their own. When QA reports the same kind of mistake a second time, it marks the finding **Repeat**, and the bot that made it proposes a one-line rule for its lessons log in `.claude/lessons/` as a pull request. The customer merges it or says no. Each bot reads its own log before it starts, and the logs are condensed rather than left to grow.

Dependabot (`.github/dependabot.yml`) opens weekly pull requests for Cargo crates and GitHub Actions. They go through CI and the customer merges them; no bot merges one.

## Commands

- Format: `cargo fmt --all --check`
- Lint: `cargo clippy --workspace --all-targets -- -D warnings`
- Test: `cargo test --workspace` (one test: `cargo test -p <crate> --test <file> <name>`)
- Database tests use testcontainers, so Docker must be running.

## Rules that are easy to miss

- Household data, the home area, accounts, history and keys never go in this repo. Tests and demos use the made-up sample household and recorded responses only, never live sites.
- Collect only from sources whose `terms_status` is `ok`. Keep short facts and a link; never copy descriptions or photos.
- Store times in UTC, show them in America/New_York. Test the March clock change.
- A missing price is Unknown, never Free. Every card has a source name and link.
- A request to a source runs one at a time, at least 10 seconds apart, and sends a User-Agent.
- Changes to the tech stack (a new crate family, framework or service) are proposed on an Issue with the `stack-change` label first.
- Anything outside the app's purpose, finding things to do around Columbus, gets the `out-of-scope` label and no criteria unless the customer changes the spec.
- A request for another city or town fits where the app may grow, but it is a spec change: it gets the `spec-change` label and a proposal for the customer, not criteria, until the spec is updated.
