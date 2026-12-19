#!/usr/bin/env bash
# Forces reviewer subagents to run before Claude finishes a turn that edited code.
#   mark  (PostToolUse Edit|Write|MultiEdit|NotebookEdit): flag which reviews the changed file needs
#   clear (PostToolUse Agent|Task): unflag a review once its subagent has been launched
#   check (Stop): block the stop while any review is still pending
set -euo pipefail

mode="${1:?usage: review-gate.sh mark|clear|check}"
input="$(cat)"
session="$(jq -r '.session_id // "unknown"' <<<"$input")"
state_dir="${TMPDIR:-/tmp}/claude-code-review"
mkdir -p "$state_dir"

flag() { echo "$2" >"$state_dir/$session.$1"; }
pending() { [[ -f "$state_dir/$session.$1" && "$(cat "$state_dir/$session.$1")" == "dirty" ]]; }

case "$mode" in
  mark)
    path="$(jq -r '.tool_input.file_path // .tool_input.notebook_path // empty' <<<"$input")"
    project="${CLAUDE_PROJECT_DIR:-$PWD}"
    rel="${path#"$project"/}"
    case "$rel" in
      src/*|tests/*|database/*|resources/js/*|Cargo.toml|build.rs|vite.config.ts|package.json)
        flag code-reviewer dirty ;;
    esac
    case "$rel" in
      src/app.rs|src/http/*|src/routes/*|src/models/*|src/config/*|src/services/*|database/migrations/*|Cargo.toml|Cargo.lock|package.json|package-lock.json)
        flag security-reviewer dirty ;;
    esac
    ;;
  clear)
    agent="$(jq -r '.tool_input.subagent_type // empty' <<<"$input")"
    case "$agent" in
      code-reviewer|security-reviewer) flag "$agent" clean ;;
    esac
    ;;
  check)
    # A second stop attempt within the same turn is let through, so fixes made
    # after the review can't trap Claude in an endless review loop.
    if [[ "$(jq -r '.stop_hook_active // false' <<<"$input")" == "true" ]]; then
      exit 0
    fi
    missing=()
    pending code-reviewer && missing+=(code-reviewer)
    pending security-reviewer && missing+=(security-reviewer)
    if ((${#missing[@]})); then
      names="$(IFS=,; echo "${missing[*]}" | sed 's/,/ と /g')"
      jq -n --arg names "$names" '{
        decision: "block",
        reason: ("コードを変更しましたが、まだレビューしていません。終了する前に " + $names + " サブエージェントを呼んで変更をレビューさせてください（複数ある場合は並行して起動）。🔴 の指摘があれば直してから、結果をユーザーに報告してください。")
      }'
    fi
    ;;
esac
