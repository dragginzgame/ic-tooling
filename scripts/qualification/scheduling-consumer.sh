#!/usr/bin/env bash
# Qualify the current Scheduling rewrite against its own lock and entrypoints.
set -euo pipefail
mode=${1:-admit}
case "$mode" in
  admit|installed) [[ $# -le 1 ]] || { echo 'Select admit or installed.' >&2; exit 2; } ;;
  *) echo 'Select admit or installed.' >&2; exit 2 ;;
esac
if [[ "$mode" == installed ]]; then
  : "${SCHEDULING_POCKET_IC_BIN:?select the absolute path to a prepared PocketIC executable}"
  [[ "$SCHEDULING_POCKET_IC_BIN" == /* && -f "$SCHEDULING_POCKET_IC_BIN" && -x "$SCHEDULING_POCKET_IC_BIN" ]] || {
    echo 'SCHEDULING_POCKET_IC_BIN must select an absolute executable path.' >&2
    exit 2
  }
fi

repo="$(CDPATH='' cd -- "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd -P)"
source_checkout="${SCHEDULING_SOURCE:-$repo/../ic-scheduling}"
rewrite_checkpoint=f382bacac5461ea965e5813b56f15bd4757bf596
mkdir -p "$repo/target"
scratch="$(mktemp -d "$repo/target/scheduling-new.XXXXXXXX")"
trap 'printf "Scheduling rewrite export: %s\n" "$scratch"' EXIT
mkdir "$scratch/source"
source "$repo/scripts/qualification/local-source.sh"
export_local_source
git -C "$source_checkout" merge-base --is-ancestor "$rewrite_checkpoint" "$(cat "$scratch/source-head")" || {
  echo 'Scheduling source must descend from the qualified rewrite checkpoint' >&2
  exit 1
}
cd "$scratch/source"
export GIT_CEILING_DIRECTORIES="$repo/target"
export RUSTUP_AUTO_INSTALL=0
manifest=qualification/Cargo.toml
sha256sum Cargo.lock qualification/Cargo.lock > "$scratch/locks.sha256"
cargo metadata --manifest-path "$manifest" --format-version 1 --locked > "$scratch/metadata.json"
jq -e '. as $m |
  [.packages[] | select(.name == "ic-testkit" and
    .source == "registry+https://github.com/rust-lang/crates.io-index")] as $suppliers |
  $suppliers[0].id as $testkit |
  ($suppliers | length == 1) and
  all(["once-driver", "executor-driver"][]; . as $name |
    [$m.packages[] | select(.name == $name)] as $drivers |
    $drivers[0].id as $driver |
    ($drivers | length == 1) and
    any($m.resolve.nodes[] | select(.id == $driver) | .deps[]; .name == "ic_testkit" and .pkg == $testkit) and
    all($m.resolve.nodes[] | select(.id == $driver) | .deps[]; .name != "pocket_ic")) and
  any($m.resolve.nodes[] | select(.id == $testkit) | .features[]; . == "held-reply-fixtures")
' "$scratch/metadata.json" >/dev/null || {
  echo 'Expected Scheduling rewrite drivers with one locked registry Testkit and held-reply fixtures.' >&2
  exit 1
}
for driver in once-driver executor-driver; do
  cargo tree --manifest-path "$manifest" -p "$driver" -e normal,build --prefix none --locked > "$scratch/$driver-tree.txt"
done
rg -q '^wat v' "$scratch/once-driver-tree.txt"
if rg -q '^(wat|ic-platform|ic-platform-protocol|ic-platform-types) v' "$scratch/executor-driver-tree.txt"; then
  echo 'Executor unexpectedly selects optional fixture dependencies.' >&2
  exit 1
fi

if [[ "$mode" == installed ]]; then
  "$SCHEDULING_POCKET_IC_BIN" --version > "$scratch/server-version.txt"
  sha256sum "$SCHEDULING_POCKET_IC_BIN" > "$scratch/server.sha256"
  for entrypoint in check-once check-executor check-metrics; do
    env -u IC_TESTKIT_POCKET_IC_URL make "$entrypoint" POCKET_IC_BIN="$SCHEDULING_POCKET_IC_BIN" 2>&1 |
      tee "$scratch/$entrypoint.log"
  done
  sha256sum --check "$scratch/server.sha256"
else
  CARGO_TARGET_DIR="$repo/target/scheduling-new-consumer-build" \
    cargo check --manifest-path "$manifest" -p once-driver -p executor-driver --all-targets --locked
fi
sha256sum --check "$scratch/locks.sha256"
