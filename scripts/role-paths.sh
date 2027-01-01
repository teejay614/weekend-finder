#!/usr/bin/env bash
# Shared path rules for the four build agents.
# Source this file, then call: path_kind <path>
# Kinds: test, guarded, manifest, design, lessons-<role>, docs, code
#   test    - test code and recorded fixtures (Developer bot)
#   guarded - agent instructions, CI and these scripts (the customer only)
#   manifest - Cargo.toml, Cargo.lock, package.json and lock files (Developer)
#   design  - design notes and the design system in docs/design/ (Designer bot)
#   lessons-<role> - .claude/lessons/<role>.md, that bot's own lessons log
#             (only that bot, through a pull request the customer merges)
#   docs    - PRDs, review notes and other docs (Product, Developer, QA)
#   code    - everything else (Developer bot)

path_kind() {
  local p="${1#./}"
  case "$p" in
    .claude/lessons/*/*)
      echo guarded ;;
    .claude/lessons/*.md)
      local name="${p#.claude/lessons/}"
      echo "lessons-${name%.md}" ;;
    .claude/agents/*|.claude/lessons/*|.claude/settings.json|CLAUDE.md|.github/workflows/*|.github/dependabot.yml|scripts/role-paths.sh|scripts/check-agent-roles.sh|scripts/hooks/*)
      echo guarded ;;
    tests/*|*/tests/*|*_test.rs|*.test.ts|*.test.tsx|*.spec.ts|*.spec.tsx|e2e/*|*/e2e/*|playwright.config.*)
      echo test ;;
    Cargo.toml|*/Cargo.toml|Cargo.lock|package.json|*/package.json|package-lock.json|*/package-lock.json|pnpm-lock.yaml)
      echo manifest ;;
    docs/design/*)
      echo design ;;
    docs/*|*.md)
      echo docs ;;
    *)
      echo code ;;
  esac
}

# role_may_change <role> <kind> -> exit 0 if allowed
role_may_change() {
  # Each bot may change its own lessons log and no other.
  [ "$2" = "lessons-$1" ] && return 0
  case "$1:$2" in
    product:docs) return 0 ;;
    designer:design) return 0 ;;
    qa:docs) return 0 ;;
    developer:code|developer:test|developer:docs|developer:manifest) return 0 ;;
    *) return 1 ;;
  esac
}
