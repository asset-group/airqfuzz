#!/usr/bin/env bash

source venv/bin/activate

export TARGET=target-nxp
# export HOOK_FILE=$TARGET/hook_without_fuzzer.rs
export HOOK_FILE=$TARGET/hook.rs



count=0
while [ true ]; do
    echo "Run #$count"
    cargo run --release --bin hoedur-arm 3>&1 1>&2 2>&3 -- \
        --config $TARGET/config.yml \
        --debug \
        --trace \
        --hook $HOOK_FILE \
        run $1
    ((count++))
    sleep 1
done