#!/usr/bin/env bash
# CI role guard. Checks every commit in <base>..<head>.
# A commit made by a build agent carries a trailer line:
#   Agent-Role: product | designer | developer | qa
# Commits with no trailer are the customer's own and are not limited.
# Usage: scripts/check-agent-roles.sh <base-ref> <head-ref>
set -euo pipefail
here="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
# shellcheck source=role-paths.sh
. "$here/role-paths.sh"

base="${1:?base ref}"; head="${2:?head ref}"
fail=0
for sha in $(git rev-list --no-merges "$base..$head"); do
  role="$(git log -1 --format='%(trailers:key=Agent-Role,valueonly)' "$sha" | tr -d '[:space:]' | tr '[:upper:]' '[:lower:]')"
  [ -z "$role" ] && continue
  case "$role" in product|designer|developer|qa) ;; *)
    echo "::error::$sha has unknown Agent-Role '$role'"; fail=1; continue ;;
  esac
  while IFS= read -r path; do
    [ -z "$path" ] && continue
    kind="$(path_kind "$path")"
    if ! role_may_change "$role" "$kind"; then
      echo "::error file=$path::$sha ($role) may not change $kind files: $path"
      fail=1
    fi
  done < <(git diff-tree --no-commit-id --name-only -r "$sha")
  if [ "$role" = developer ]; then
    # Rust tests live in each crate's tests/ folder, and no test is skipped.
    if git show --format= --unified=0 "$sha" | grep -E '^\+' | grep -v '^+++' | grep -qE '#\[(cfg\(test\)|ignore)'; then
      echo "::error::$sha (developer) adds #[cfg(test)] or #[ignore]; put tests in tests/ and never skip one"
      fail=1
    fi
  fi
done
if [ "$fail" -ne 0 ]; then
  echo "Role guard failed. See docs in CLAUDE.md under 'Who may change what'."
  exit 1
fi
echo "Role guard passed."
