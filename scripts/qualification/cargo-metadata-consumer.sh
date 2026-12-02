#!/usr/bin/env bash
# Current read-only consumer exports; Toko owns every transaction and rollback.
set -euo pipefail
repo="$(CDPATH='' cd -- "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
: "${CARGO_RELEASE_METADATA_EDITOR:?select an absolute prepared ic-cargo-metadata executable}"
[[ "$CARGO_RELEASE_METADATA_EDITOR" == /* && -f "$CARGO_RELEASE_METADATA_EDITOR" && -x "$CARGO_RELEASE_METADATA_EDITOR" ]] || {
  echo 'CARGO_RELEASE_METADATA_EDITOR must name an absolute executable file.' >&2
  exit 2
}
version="$(cargo metadata --manifest-path "$repo/Cargo.toml" --format-version 1 --no-deps --locked |
  jq -er --arg manifest "$repo/crates/ic-cargo-metadata/Cargo.toml" '.packages[] | select(.manifest_path == $manifest) | .version')"
if ! identity="$("$CARGO_RELEASE_METADATA_EDITOR" --version)" || [[ "$identity" != "ic-cargo-metadata $version" ]]; then
  printf 'Expected candidate ic-cargo-metadata %s at %s.\n' "$version" "$CARGO_RELEASE_METADATA_EDITOR" >&2
  exit 2
fi
mkdir -p "$repo/target"
scratch="$(mktemp -d "$repo/target/cargo-metadata-consumer.XXXXXXXX")"
trap 'printf "Metadata consumer evidence: %s\n" "$scratch"' EXIT
source "$repo/scripts/qualification/local-source.sh"
run_root="$scratch"
for owner in toko-tooling ic-scheduling; do
  scratch="$run_root/$owner"
  mkdir -p "$scratch/source"
  source_checkout="$repo/../$owner"
  if [[ "$owner" == ic-scheduling ]]; then
    source_checkout="${SCHEDULING_SOURCE:-$source_checkout}"
  fi
  export_local_source
done
scratch="$run_root"
shasum -a 256 "$CARGO_RELEASE_METADATA_EDITOR" > "$scratch/editor.sha256"
printf '%s\n' "$identity" > "$scratch/editor-version.txt"
export RUSTUP_AUTO_INSTALL=0
export TMPDIR="$scratch/runtime"
mkdir "$TMPDIR"
shared="$scratch/toko-tooling/source/scripts/ci"
bash "$shared/test-cargo-release-metadata.sh" > "$scratch/coordinated.log" 2>&1
bash "$shared/test-cargo-qualification-release.sh" --case release > "$scratch/multi-lock.log" 2>&1
export GIT_CEILING_DIRECTORIES="$repo/target"
consumer="$scratch/ic-scheduling/source"
(
  CDPATH='' cd -- "$consumer"
  unset CARGO_RELEASE_METADATA_EDITOR
  export TOKO_TOOLING_STORE="${TOKO_TOOLING_STORE:-$repo/target/scheduling-metadata-tools}"
  bash ci/metadata-editor.sh > /dev/null
  editor="$(bash ci/metadata-editor.sh --check)"
  printf '%s\n' "$editor" > "$scratch/scheduling-editor-path"
  "$editor" --version > "$scratch/scheduling-editor-version.txt"
  shasum -a 256 "$editor" > "$scratch/scheduling-editor.sha256"
  node qualification/release-check.mjs
  shasum -a 256 -c "$scratch/scheduling-editor.sha256"
) > "$scratch/scheduling.log" 2>&1
shasum -a 256 -c "$scratch/editor.sha256"
printf 'Toko coordinated and multi-lock transactions passed with %s.\n' "$identity"
printf 'Scheduling release checks passed with its own selection: %s.\n' "$(cat "$scratch/scheduling-editor-version.txt")"
