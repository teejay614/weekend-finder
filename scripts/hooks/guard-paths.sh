#!/usr/bin/env bash
# PreToolUse hook for the build agents. Blocks an Edit or Write to a file
# that the agent's role may not change. Usage: guard-paths.sh <role>
# Exit 2 blocks the tool call and sends the reason back to the agent.
role="${1:?role}"
here="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# shellcheck source=../role-paths.sh
. "$here/role-paths.sh"
input="$(cat)"
file="$(printf '%s' "$input" | sed -n 's/.*"file_path"[[:space:]]*:[[:space:]]*"\([^"]*\)".*/\1/p' | head -n 1)"
[ -z "$file" ] && exit 0
root="${CLAUDE_PROJECT_DIR:-$(pwd)}"
rel="${file#"$root"/}"
kind="$(path_kind "$rel")"
if role_may_change "$role" "$kind"; then
  exit 0
fi
echo "Blocked: the $role agent may not change $kind files ($rel). See 'Who may change what' in CLAUDE.md." >&2
exit 2
