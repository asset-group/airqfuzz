# KW41Z U-Fuzz Path Feedback

## Purpose

The U-Fuzz optimizer needs one numeric score after each non-terminal firmware
input execution. The score measures divergence from the canonical, unmutated
KW41Z BLE execution represented by
`target-nxp/good_input/input-217.bin`.

## Canonical Reference

The current reference is stored in
`target-nxp/unique_basic_block_vec_ref.txt`.

- It contains 4,361 addresses, plus one comment line.
- Addresses are unique basic-block PCs in first-seen execution order.
- SHA-256:
  `5e322325f8e0b38cb4c011e3e1cd23373cbea562e4b3ff9a3445412bf25f46a6`.
- The generating replay reached ATT Exchange MTU Response and SMP Pairing
  Failed with 6,075,091 executed basic blocks, 8 causal interrupts, and 211 MMIO
  input reads.

To regenerate it after an intentional firmware, hook, or peripheral change:

```bash
AIRQFUZZ_PATH_REFERENCE_OUT=target-nxp/unique_basic_block_vec_ref.txt \
  ./run-input-nxp.sh target-nxp/good_input/input-217.bin
```

`run-input-nxp.sh` must select `target-nxp/hook_without_fuzzer.rs` while
generating the reference so U-Fuzz cannot mutate the canonical packets.

## Complete Basic-Block Capture

`qemu-rs/src/coverage.rs` records the path inside `add_basic_block()`. This is
important because QEMU calls that function on the fast path for every translated
basic block, while `EmulatorData::on_basic_block()` is intentionally sampled in
larger steps for performance and interrupt scheduling.

The recorder keeps:

- A set for uniqueness.
- A vector for first-seen order.
- No repeated occurrences of a previously observed PC.

Recording is opt-in. It starts only when the U-Fuzz hook enables feedback or
when the one-time reference-export environment variable is present.

## Bootstrap Handling

Hoedur first runs an empty input until the first modeled input read, then runs
the requested input. `feedback_run_index` in `emulator/src/lib.rs` excludes that
first bootstrap path from reference export and numeric optimizer feedback.

The old `lib_reference.rs` used `execu_counter % 2`. That assumption is unsafe
for fuzzing because after the one bootstrap run, each mutation normally causes
one execution, not a permanent pair of runs. It could therefore report only
every other mutation. The active implementation skips exactly run 1 and reports
every later execution.

## Path Fitness Metric

U-Fuzz maximizes the numeric feedback. Therefore a distance that counts a
missing canonical suffix is counterproductive: terminating early can produce a
large value even though the firmware reached less code.

The active metric instead combines ordered canonical depth and truly novel
basic blocks:

```text
depth = number of reference PCs observed in monotonically increasing
        reference order
novel = number of session PCs absent from the complete reference set
score = depth * 10,000 + min(novel, 9,999)
```

Properties:

- A truncated execution has less depth and therefore a lower score.
- Missing canonical suffixes are never rewarded.
- Novel blocks inserted between canonical blocks do not destroy accumulated
  depth.
- Skipped canonical blocks do not count as depth.
- One additional ordered canonical block always outweighs any novelty credit,
  preventing shallow malformed executions from dominating deep protocol runs.
- The canonical 4,361-block reference scores 43,610,000.

The novelty cap is part of the score only. The complete uncapped novel-block
count is retained in the log for analysis.

## U-Fuzz Field-Mutation Audit

The current U-Fuzz implementation does not learn a probability for each packet
field. In `/home/user/U-Fuzz/src/ble_realtime_fuzzer.cpp`:

- Each protocol layer is enabled independently using the fixed
  `DefaultMutationProbability` value, currently `0.2`.
- Every field in the current state compares its random draw with the same
  optimizer value at `WDFitness.x[GetCurrentStateGlobalOffset()]`.
- The optimizer is initialized from `TotalStatesLayers(1)`, so its dimensions
  describe state/layer positions, not stable field identities.
- A selected field is replaced by writing one random byte at the field's start
  offset. The code does not apply the dissector field bitmask and does not use
  the configured mutator list.
- Traversal stops after `MaxFieldsMutation`, currently `2`. Because fields are
  visited in dissector order, early header fields get more opportunities before
  the cap is reached. This explains the observed tendency to mutate the BLE
  length/header byte even though the nominal Bernoulli threshold is shared.

The recommended redesign is a two-phase per-field policy:

1. Give every stable field identity the same initial probability. A useful key
   is `(state, protocol, field abbreviation, bit offset, bit width)`.
2. Update each field's preference from the new path fitness and terminal
   outcomes, while retaining explicit exploration so low-ranked fields never
   become impossible to select.

Field selection should happen before mutation, without ordered early exit.
Sample up to `MaxFieldsMutation` distinct eligible fields uniformly at first,
then use an exploration/exploitation policy such as UCB or Thompson sampling.
The selected mutator must respect the field bitmask and width. U-Fuzz source was
audited but not changed as part of the emulator-side fitness update.

The ordered early-exit bias is measurable. With independent field probability
`p = 0.2` and a cap of two selected fields, field `i` is considered only when at
most one of the preceding `i - 1` fields was selected:

```text
P(field i is mutated) = p * P(Binomial(i - 1, p) <= 1)
```

This gives approximately 20% for field 1, 16.4% for field 5, 8.7% for field
10, and 1.7% for field 20. Therefore equal thresholds do not produce equal
effective probabilities when traversal stops as soon as two earlier fields are
chosen.

## Implemented Adaptive Field Selection

The active Docker checkout at
`/home/user/U-Fuzz/src/ble_realtime_fuzzer.cpp` now separates two decisions:

1. The existing `WDFitness` state/layer value decides whether the current
   packet is mutated.
2. A per-field bandit decides which fields are mutated after all eligible
   fields have been collected.

Before modification, the following requested backups were created:

- `/home/user/U-Fuzz/src/ble_realtime_fuzzer.cpp_Duplicate`
- `/home/user/U-Fuzz/CMakeLists.txt_Duplicate`
- `/home/user/U-Fuzz/bin/ble_realtime_fuzzer_Duplicate`

For every selected packet, the new implementation:

- Traverses the complete eligible dissector tree before changing packet bytes.
- Excludes the BLE Access Address as before.
- Deduplicates aliases that describe the same byte offset, length, and bitmask.
- Identifies a field by state name, Wireshark abbreviation/name, byte offset,
  byte length, and bitmask.
- Gives untried fields equal random cold-start selection.
- Keeps 20% uniform exploration after cold start.
- Uses UCB for the remaining exploitation decisions:

```text
mean_field_reward
  + sqrt(log(total_field_selections + 1) / field_selections)
```

- Preserves the original variable mutation count. It performs independent
  probability draws across the complete candidate count, caps the result at
  `MaxFieldsMutation`, and then selects that many field identities without
  replacement. Thus a packet may receive zero, one, or two mutations with the
  current configuration, without tying early traversal order to field choice.
- Preserves unrelated bits for one-byte masked fields; unmasked or wider fields
  retain the previous first-byte random replacement behavior.

The numeric basic-block fitness is still necessary, but it is not sufficient
by itself for field optimization. It says whether the complete firmware run was
valuable; it does not identify which mutated field caused that result. The
fuzzer therefore records the selected field keys until feedback arrives and
attributes a state-normalized reward to them.

For normal numeric feedback, each protocol state maintains a running mean and
variance. Field reward is the clipped z-score of the new path fitness relative
to earlier fitness values observed for that state. This keeps the UCB reward on
a useful scale even though absolute path-fitness values are tens of millions.
`Crash` and `exithook` currently receive a terminal field reward of 5.0.

The emulator no longer maps `StopReason::Panic` to the U-Fuzz `Crash` command.
Rust, Python, Scapy, or hook panics belong to the harness, while firmware panic
and assertion functions are already represented by configured exit hooks. This
prevents malformed BLE length fields from being rewarded for crashing packet
parsing rather than the KW41Z firmware.

The target was enabled in `/home/user/U-Fuzz/CMakeLists.txt` and built with:

```text
cmake -B build
cmake --build build --target ble_realtime_fuzzer -j2
```

End-to-end validation on September 24, 2026 showed adaptive mutations across
LL Length, LL Version, Scan Request, and SMP Pairing packets. The emulator sent
the new path-fitness values successfully, including the canonical 43,610,000
score and a mutation-diverted 42,380,007 score. The canonical validation still
reached ATT MTU Response and SMP Pairing Failed. A subsequent 30-second
variable-count smoke test recorded 840 one-field mutations and 3,268 two-field
mutations; no fuzzer process or port 5555/9000 listener remained afterward.

## Communication

`target-nxp/hook.rs` enables feedback through:

```text
common::enable_ufuzz_feedback(
    "target-nxp/unique_basic_block_vec_ref.txt"
)
```

The addresses and ports remain compatible with the historical setup:

- Source socket: `127.0.0.1:8888`.
- Crash detector: UDP `127.0.0.1:6666`.
- U-Fuzz command/fitness listener: UDP `127.0.0.1:9000`.
- BLE packet mutation: ZMQ `tcp://127.0.0.1:5555`.

For a non-terminal result, the emulator sends the decimal score to UDP 9000.
U-Fuzz parses it with `std::stoi`, calls
`WDFitness.Iteration((double)path_diff)`, and resets its protocol state machine.

For terminal results, the emulator sends a detailed detector reason to UDP
6666 and one command to UDP 9000:

- Fatal exception, non-executable execution, ROM write, or emulator panic:
  `Crash`.
- Configured exit hook: `exithook`.

Terminal executions do not also send a numeric score.

## Validation

The canonical export log is `/tmp/kw41z-path-reference.log`.

An earlier end-to-end U-Fuzz replay used the real Docker engine and fuzzing
hook. Under the retired suffix-distance metric, U-Fuzz mutated two inbound
data-channel PDUs, the firmware session contained 4,002 unique blocks, and the
emulator sent score 419. The engine printed:

```text
Notification Received: 419
this is the received msg: 419
this is the path diff: 419
```

The replay still reached ATT Exchange MTU Request before the mutation-diverted
path ended. Its local log is `/tmp/kw41z-ufuzz-feedback-run.log`; the container
test log was `/tmp/airqfuzz-feedback-test.log`. The value 419 is retained only
as historical transport validation and is not comparable with the new fitness
scale.
