#!/usr/bin/env bash
# Shared path rules for the three build agents.
# Source this file, then call: path_kind <path>
# Kinds: test, guarded, manifest, docs, code
#   test    - test code and recorded fixtures (Tester bot only)
#   guarded - agent instructions, CI and these scripts (the customer only)
#   manifest - Cargo.toml, Cargo.lock, package.json and lock files (Tester
#             for dev-dependencies, Developer for dependencies)
#   docs    - documentation and designs (Product bot, or anyone)
#   code    - everything else (Developer bot)

path_kind() {
  local p="${1#./}"
  case "$p" in
    .claude/agents/*|.claude/settings.json|CLAUDE.md|.github/workflows/*|scripts/role-paths.sh|scripts/check-agent-roles.sh|scripts/hooks/*)
      echo guarded ;;
    tests/*|*/tests/*|*_test.rs|*.test.ts|*.test.tsx|*.spec.ts|*.spec.tsx|e2e/*|*/e2e/*|playwright.config.*)
      echo test ;;
    Cargo.toml|*/Cargo.toml|Cargo.lock|package.json|*/package.json|package-lock.json|*/package-lock.json|pnpm-lock.yaml)
      echo manifest ;;
    docs/*|*.md)
      echo docs ;;
    *)
      echo code ;;
  esac
}

# role_may_change <role> <kind> -> exit 0 if allowed
role_may_change() {
  case "$1:$2" in
    product:docs) return 0 ;;
    tester:test|tester:manifest) return 0 ;;
    developer:code|developer:docs|developer:manifest) return 0 ;;
    *) return 1 ;;
  esac
}
