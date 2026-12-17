#!/usr/bin/env bash

source venv/bin/activate

export TARGET=target-nxp-multiversion
# export HOOK_FILE=$TARGET/hook_without_fuzzer.rs
export HOOK_FILE=$TARGET/hook.rs


INPUT="${1:-$TARGET/good_input/input-sdk220-default-full-path.bin}"

# Build once before entering the replay loop. Re-running `cargo run` for every
# iteration needlessly rechecks the full workspace and repeats compiler warnings.
cargo build --release --bin hoedur-arm
HOEDUR_BIN="$(pwd)/target/release/hoedur-arm"
export LD_LIBRARY_PATH="$(pwd)/target/release${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"

count=0
while true; do
    echo "Run #$count"
    "$HOEDUR_BIN" 3>&1 1>&2 2>&3 \
        --config "$TARGET/config.yml" \
        --debug \
        --hook "$HOOK_FILE" \
        run "$INPUT"
    ((count++))
    sleep 1
done
