#!/usr/bin/env bash
# Current Query presentation only; no network reports or sibling edits.
set -euo pipefail
repo="$(CDPATH='' cd -- "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
source_checkout="${QUERY_SOURCE:-$repo/../ic-query}"
mkdir -p "$repo/target"
scratch="$(mktemp -d "$repo/target/query-consumer.XXXXXXXX")"
trap 'printf "Query qualification export: %s\n" "$scratch"' EXIT
mkdir "$scratch/source"
source "$repo/scripts/qualification/local-source.sh"
export_local_source
export GIT_CEILING_DIRECTORIES="$repo/target"
export CARGO_TARGET_DIR="$repo/target/query-consumer-build"
CDPATH='' cd -- "$scratch/source"
cp Cargo.lock "$scratch/original.lock"
text_manifest="$repo/crates/ic-host-text/Cargo.toml"
patches=(--config "patch.crates-io.ic-host-text.path=$(jq -Rn --arg path "${text_manifest%/*}" '$path')")
cargo metadata "${patches[@]}" --format-version 1 > "$scratch/metadata.json"
jq -e --arg manifest "$text_manifest" '
  . as $m | [.packages[] | select(.name == "ic-host-text")] as $text |
  ($text | length == 1) and $text[0].source == null and $text[0].manifest_path == $manifest and
  any(.packages[] | select(.name == "ic-query-cli"); .id as $id |
    any($m.resolve.nodes[] | select(.id == $id) | .deps[]; .pkg == $text[0].id))
' "$scratch/metadata.json" >/dev/null
cargo run --manifest-path "$repo/Cargo.toml" -p ic-cargo-qualification --locked --quiet -- \
  verify-external-lock "$scratch/original.lock" Cargo.lock 1048576
source "$repo/scripts/qualification/consumer-cases.sh"
run_cases ic-query-cli --bin=icq presentation::tests:: topology::tests::
