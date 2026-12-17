#!/usr/bin/env bash

source venv/bin/activate

export TARGET=target-nxp-multiversion
export HOOK_FILE=$TARGET/hook_without_fuzzer.rs
# export HOOK_FILE=$TARGET/hook.rs


INPUT="${1:-$TARGET/good_input/input-sdk220-default-full-path.bin}"

cargo run --release --bin hoedur-arm 3>&1 1>&2 2>&3 -- \
    --config "$TARGET/config.yml" \
    --debug \
    --hook "$HOOK_FILE" \
    run "$INPUT"
