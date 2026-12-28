#!/usr/bin/env bash
# Reuse only a report produced by the current job's successful full-golden test.
set -euo pipefail

inputs_clean() {
    local changed
    changed=$(git status --porcelain --ignored=matching --untracked-files=all -- src cases golden spec runner crates mac tests Cargo.toml Cargo.lock rust-toolchain.toml .cargo build.rs) || return 1
    [ -z "$changed" ]
}

case "${1:-}" in
    prepare)
        if [[ "${GITHUB_EVENT_NAME:-}" != pull_request && ! -v KIKIZAKE_GOLDEN && -n "${RUNNER_TEMP:-}" ]] &&
            inputs_clean && head=$(git rev-parse HEAD) &&
            dir=$(mktemp -d "$RUNNER_TEMP/kikizake-coverage.XXXXXXXX") &&
            printf '%s\n' "$head" > "$dir/head"; then
            printf '%s\n' "$dir/coverage.md"
        fi
        ;;
    report)
        path="${2:-}"
        if [[ -n "$path" && -f "$path" && -r "$path" && -s "$path" && ! -L "$path" && ! -v KIKIZAKE_GOLDEN ]] &&
            inputs_clean && head=$(git rev-parse HEAD) &&
            [ -f "$(dirname -- "$path")/head" ] &&
            recorded=$(cat -- "$(dirname -- "$path")/head") && [ "$head" = "$recorded" ]; then
            cat -- "$path"
        else
            cargo run -q --release -- coverage
        fi
        ;;
    *) exit 2 ;;
esac
