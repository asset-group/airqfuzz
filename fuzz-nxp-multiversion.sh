#!/usr/bin/env bash

set -euo pipefail

source venv/bin/activate

export TARGET=target-nxp-multiversion
export HOOK_FILE="$TARGET/hook.rs"
export CORPUS_FOLDER="$TARGET/runs"

mkdir -p "$CORPUS_FOLDER"

cargo run --release --bin hoedur-arm 3>&1 1>&2 2>&3 -- \
    --name KW41Z-SDK-2.2.0 \
    --config "$TARGET/config.yml" \
    --hook "$HOOK_FILE" \
    --debug \
    fuzz \
    --statistics \
    --archive-dir "$CORPUS_FOLDER" \
    | tee "$TARGET/log-fuzzing.txt"
