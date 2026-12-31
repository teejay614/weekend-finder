# Weekend finder

A personal, weather-aware feed of things for one household to do this weekend. Columbus, Ohio is the first and only city in the current spec. The customer is the repo owner, and the app is for the owner's own household. The repo is public as a showcase.

- Spec: `docs/spec.md` (read the sections your task touches)
- Current plan: `docs/superpowers/plans/2026-12-30-data-pipeline-and-feed-api.md` (read the task you are on, not the whole plan)

## How work happens: three amigos

Every task goes through three build agents, each its own session, defined in `.claude/agents/`. Start one with `claude --agent product`, `claude --agent tester` or `claude --agent developer`.

1. **Product** writes Given/When/Then acceptance criteria on the task's GitHub Issue and adds the `needs-approval` label.
2. **The customer** approves by adding the `criteria-approved` label. Nothing is tested or built before that label is on the Issue.
3. **Tester** writes the failing tests from the approved criteria, runs them to see them fail for the right reason, and pushes them first on the task branch.
4. **Developer** writes code until those tests pass. It never changes tests.
5. **Tester** reviews the pull request from the spec, the criteria, the tests and the diff only, and adds tests for anything missed.
6. **The customer** reviews and merges. No agent merges, approves its own work, or pushes to `main`.

One Issue, one branch (`task/<issue-number>-<short-name>`), one pull request.

## Who may change what

Every agent commit ends with a trailer line naming its role, for example `Agent-Role: developer`. CI (`scripts/check-agent-roles.sh`) and each agent's edit hook enforce these rules; they are not suggestions.

| Role | May change |
|---|---|
| product | `docs/` and other Markdown |
| tester | test files (`tests/`, `*/tests/`, `*_test.rs`, `*.test.ts`, `*.spec.ts`, `e2e/`), recorded fixtures, dev-dependencies in manifests |
| developer | source code, config, manifests, docs |
| customer only | `CLAUDE.md`, `.claude/`, `.github/workflows/`, `scripts/role-paths.sh`, `scripts/check-agent-roles.sh`, `scripts/hooks/` |

Rust tests live in each crate's `tests/` folder, never in `#[cfg(test)]` modules inside `src/`, so the guard can see them. Never add `#[ignore]`, skip a test, or weaken an assertion to get to green.

If an agent needs a change outside its role, it says so on the Issue or pull request and stops.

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
