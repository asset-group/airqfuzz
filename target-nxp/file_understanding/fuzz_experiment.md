# NXP directed-fuzz experiment

## Goal

Run Hödur in **fuzz mode** against the NXP BLE target and measure how often, and
how quickly, a newly generated input completes the modeled peer exchange:

- `TX: ATT_EXCHANGE_MTU_RSP`
- `TX: SM_PAIRING_FAILED_0x05`

Compare three guidance conditions:

1. `unguided` — no weight hook.
2. `pool` — reverse-callgraph weights from the provided relevant pool
   (`target-nxp/relevant_function_pool.txt`).
3. `semantic` — reverse-callgraph weights from the function list selected by
   BGE-M3 semantic search over the Zephyr keyword set.

The peer protocol is intentionally modeled in `hook_without_fuzzer.rs`; the
fuzzer explores the NXP-side MMIO register path. The experiment therefore
measures NXP-side completion probability and latency, not discovery of the peer
protocol.

## Inputs

- Firmware: `target-nxp/nxp-ble.elf`, `target-nxp/nxp-ble.bin`
- Emulator config: `target-nxp/config.yml`
- Target hook: `target-nxp/hook_without_fuzzer.rs`
- Pool roots: `target-nxp/relevant_function_pool.txt` (1,304 functions)
- Zephyr semantic queries: `gen-ble-weigths.sh` (12 queries)
- BGE-M3 model: `BAAI/bge-m3`, run locally; no embedding service

## Prerequisites

Project environment:

```bash
source venv/bin/activate
# The emulator embeds Python for the modeled BLE peer.
# scapy must be importable by the embedded interpreter:
export VIRTUAL_ENV="$PWD/venv"
export PATH="$VIRTUAL_ENV/bin:$PATH"
export PYTHONPATH="$VIRTUAL_ENV/lib/python3.12/site-packages"
export LD_LIBRARY_PATH="$PWD/target/release"
```

Binary Ninja must be usable from `venv` (it is used by
`target-nxp/generate_reverse_weights.py`).

BGE-M3 environment (separate to avoid changing the project venv):

```bash
python3 -m venv venv-bm3
venv-bm3/bin/pip install torch --index-url https://download.pytorch.org/whl/cpu
venv-bm3/bin/pip install sentence-transformers
```

The first semantic-search run downloads `BAAI/bge-m3` (~2.3 GB). Set
`HF_HOME` to a persistent cache if desired.

## Generate weights

### Pool weights

```bash
REPO="$PWD"
WORK=/tmp/nxp-fuzz-experiment
mkdir -p "$WORK/pool" "$WORK/semantic"

venv/bin/python target-nxp/generate_reverse_weights.py \
  --elf target-nxp/nxp-ble.elf \
  --roots target-nxp/relevant_function_pool.txt \
  --output "$WORK/merged-pool.json"

cp "$WORK/merged-pool.json" "$WORK/pool/"
(
  cd "$WORK/pool"
  PYTHONPATH="$REPO/scripts" \
  "$REPO/venv/bin/python" "$REPO/scripts/symbol-analyzer.py" \
    merge-calltraces . --output-file merged-pool.json
)

# Strict trace map: one entry per resolved pool root, no caller expansion.
venv/bin/python target-nxp/generate_reverse_weights.py \
  --elf target-nxp/nxp-ble.elf \
  --roots target-nxp/relevant_function_pool.txt \
  --strict \
  --output "$WORK/strict-pool.json"

mkdir -p "$WORK/trace"
cp "$WORK/strict-pool.json" "$WORK/trace/"
(
  cd "$WORK/trace"
  PYTHONPATH="$REPO/scripts" \
  "$REPO/venv/bin/python" "$REPO/scripts/symbol-analyzer.py" \
    merge-calltraces . --output-file merged-trace.json
)
```

`merge-calltraces` writes `hook-weights.rs` and `hook-traces.rs` in the current
directory. Use separate directories for the pool and semantic maps.

### Semantic weights

```bash
mkdir -p "$WORK/semantic"
HF_HOME="$WORK/hf-cache" \
venv-bm3/bin/python target-nxp/semantic_search_bm3.py \
  --elf target-nxp/nxp-ble.elf \
  --output "$WORK/semantic_roots.json"

venv/bin/python target-nxp/generate_reverse_weights.py \
  --elf target-nxp/nxp-ble.elf \
  --roots "$WORK/semantic_roots.json" \
  --output "$WORK/merged-semantic.json"

cp "$WORK/merged-semantic.json" "$WORK/semantic/"
(
  cd "$WORK/semantic"
  PYTHONPATH="$REPO/scripts" \
  "$REPO/venv/bin/python" "$REPO/scripts/symbol-analyzer.py" \
    merge-calltraces . --output-file merged-semantic.json
)
```

The semantic search uses the twelve Zephyr queries by default:

```text
smp pairing
att message
gatt message
l2cap message
link layer message
bluetooth advertisement indication
bluetooth scan response
bluetooth gap profile
bluetooth radio phy transmit
bluetooth radio phy receive
bluetooth radio interrupt
bluetooth radio handling
```

## Trace hook

For coverage and completion timing, use a trace hook over the strict pool
(1,304 functions) and add a per-execution marker:

```bash
(
  cd "$WORK/trace"
  python3 - <<'PY'
from pathlib import Path
p = Path("hook-traces.rs")
s = p.read_text()
assert "pub fn main(api) {" in s
s = s.replace(
    "pub fn main(api) {",
    'pub fn main(api) {\n    api.on_prepare_run(|| log::info!("QPFUZZ_RUN"));',
    1,
)
Path("hook-traces-runmark.rs").write_text(s)
PY
)
```

The strict trace hook is used for all three conditions, so coverage denominators
are comparable. The semantic weight map can still cover functions outside the
strict pool; only the weight hook changes between conditions.

## Run a campaign

```bash
SEED=7
python3 -c "from pathlib import Path; Path('$WORK/seed-$SEED.bin').write_bytes($SEED.to_bytes(8, 'big'))"
COND=unguided          # unguided | pool | semantic
WEIGHTS=""             # pool: $WORK/pool/hook-weights.rs
                       # semantic: $WORK/semantic/hook-weights.rs

HOOKS=(--hook "$WORK/trace/hook-traces-runmark.rs")
if [ -n "$WEIGHTS" ]; then
  HOOKS+=(--hook "$WEIGHTS")
fi

timeout 300s target/release/hoedur-arm \
  --config target-nxp/config.yml \
  --hook target-nxp/hook_without_fuzzer.rs \
  "${HOOKS[@]}" \
  --log-config "$WORK/precise-log.yml" \
  --debug \
  fuzz --statistics \
  --archive-dir "$WORK/runs/$COND-seed$SEED" \
  --seed "$WORK/seed-$SEED.bin"
```

Important:

- Do **not** pass `--import-corpus` or `--prefix-input`. Fuzz mode starts from
  an empty input and writes new inputs to the archive.
- `--seed` is an 8-byte random seed file, not an input file.
- The `timeout` stops the run; the log is the primary artifact. The archive may
  be truncated at the last tar record when the process is killed.
- `precise-log.yml` must use microsecond timestamps:

```yaml
appenders:
  stderr:
    kind: console
    target: stderr
    encoder:
      pattern: "{date(%FT%H:%M:%S%.6f%:z)} {level:7} {target} - {message}{n}"
root:
  level: info
  appenders:
    - stderr
```

## Analyze

### Completion rate and latency

For each log, parse:

- `QPFUZZ_RUN` — start of one generated-input execution.
- `TX: ==============ATT_EXCHANGE_MTU_RSP==============`
- `TX: ==============SM_PAIRING_FAILED_0x05==============`

For each run, record the first occurrence of each packet and the time from the
run marker. A run is complete when both packets occur.

Report:

- completion fraction = complete runs / all runs;
- completions per second;
- p50/p90 time from run start to `SM_PAIRING_FAILED_0x05`;
- first-input completion time separately, because it includes startup.

### Coverage

Use the existing first-hit parser:

```bash
gzip -c "$LOG" > "$LOG.gz"
target/release/symbol-analyzer \
  "$LOG.gz" "$WORK/merged-pool.json" "$WORK/coverage.csv"
```

The denominator is the number of keys in the JSON map (1,304 for the strict
pool), not the sum of weights. Plot with:

```bash
MPLBACKEND=Agg venv/bin/python scripts/symbol-analyzer.py plot-coverage \
  "$WORK/coverage.csv" --collapse-graphs --no-show-legend \
  --scale=limited --x-min 0 --x-lim 1 \
  --y-min 0 --y-lim 100 \
  --output-file "$WORK/coverage.pdf"
```

## Notes and pitfalls

- Function-entry weights increase Hödur's `Relevant Edges` and corpus energy.
  They do not change U-Fuzz's packet-mutation objective.
- The first non-empty input already follows the modeled peer sequence. Function
  weights may therefore change which inputs are retained but not whether the
  protocol completes.
- The only reliable way to improve the completion metric is to reward the
  terminal milestones or the number of completed protocol steps, or to change
  the MMIO mutation strategy.
- The embedded Python needs the project venv (`scapy`); otherwise the first
  `prepare_run` fails with `ModuleNotFoundError: No module named 'scapy'`.
- `merge-calltraces` writes `hook-weights.rs` and `hook-traces.rs` in the
  current directory. Keep separate directories for each map.

## Results from the 5-minute campaigns

Two seeds per condition, 300 seconds each, no imported inputs, strict trace
hook (1,304-function denominator). `completions/s` is the primary rate; the
fraction alone is misleading because the conditions execute different numbers
of generated inputs.

| Condition | Seed | Executions | Completions | Fraction | Completions/s | SMP p50 | SMP p90 |
|---|---:|---:|---:|---:|---:|---:|---:|
| unguided | 7 | 13,889 | 3,501 | 25.21% | 11.67 | 54.24 ms | 56.54 ms |
| pool | 7 | 12,738 | 3,450 | 27.08% | 11.50 | 54.56 ms | 57.31 ms |
| semantic | 7 | 14,227 | 3,440 | 24.18% | 11.47 | 55.33 ms | 58.03 ms |
| unguided | 8 | 15,364 | 3,500 | 22.78% | 11.67 | 54.52 ms | 56.88 ms |
| pool | 8 | 13,048 | 3,394 | 26.01% | 11.31 | 54.96 ms | 57.91 ms |
| semantic | 8 | 14,297 | 3,412 | 23.87% | 11.37 | 55.06 ms | 57.38 ms |

Condition means:

| Condition | Executions | Completions | Fraction | Completions/s | SMP p50 | SMP p90 |
|---|---:|---:|---:|---:|---:|---:|
| unguided | 14,626 | 3,500 | 23.99% | 11.67 | 54.38 ms | 56.71 ms |
| pool | 12,893 | 3,422 | 26.55% | 11.41 | 54.76 ms | 57.61 ms |
| semantic | 14,262 | 3,426 | 24.02% | 11.42 | 55.20 ms | 57.71 ms |

All three conditions reach the same **389 / 1,304 = 29.83%** strict coverage,
all in the first non-empty input. No additional strict function is discovered
in 12k-15k subsequent executions. The pool weight hook reaches a maximum of
33,103,750 `Relevant Edges`; the semantic hook reaches 21,467,041; unguided
runs have none.

Interpretation:

- Absolute completion throughput is flat at ~11.4-11.7 completions/s. Neither
  weight map makes NXP complete the peer exchange faster.
- The pool condition's higher fraction (26.55% vs 23.99%) is a denominator
  effect: it executes ~12% fewer inputs (12,893 vs 14,626) while completing a
  similar number (3,422 vs 3,500). The absolute completion rate is slightly
  lower.
- Semantic weights are also neutral-to-negative on this metric: 24.02%
  fraction, 11.42 completions/s, and ~0.8 ms higher p50 latency.
- Completion latency is ~54-55 ms p50 and ~57-58 ms p90 for all conditions;
  the first input pays ~70-74 ms because it includes startup.
- The weights change corpus energy and scheduling, not the probability that a
  given MMIO mutation completes the protocol. To improve this metric, reward
  the terminal `ATT_EXCHANGE_MTU_RSP` / `SM_PAIRING_FAILED_0x05` outcome (or
  the number of completed protocol steps) instead of function-entry hits.

The comparison plot used for this result is
`/tmp/qpfuzzer-nxp-experiment/five_min_comparison.png`; per-campaign summaries
are in `/tmp/qpfuzzer-nxp-experiment/five_min/*.summary.json`.

## SDK 2.2.0 multiversion variant

The same experiment was run against `target-nxp-multiversion` (MCUXpresso SDK
2.2.0). Use `target-nxp-multiversion/hook_without_fuzzer.rs`, not `hook.rs`:
`hook.rs` is the U-Fuzz hook and requires the ZMQ server at
`tcp://127.0.0.1:5555`. The normal hook reaches the full modeled sequence
(ADV_IND, CONNECT_REQ, LL_VERSION_IND, LL_FEATURE_RSP, LL_LENGTH_RSP,
ATT_EXCHANGE_MTU_RSP, SM_PAIRING_FAILED_0x05) without it.

Generate the maps against the 2.2.0 ELF:

```bash
MV=/tmp/qpfuzzer-nxp-multiversion-experiment
mkdir -p "$MV/pool-strict" "$MV/pool-weights" "$MV/semantic-weights" "$MV/runs"

venv/bin/python target-nxp/generate_reverse_weights.py \
  --elf target-nxp-multiversion/nxp-ble.elf \
  --roots target-nxp/relevant_function_pool.txt \
  --strict --output "$MV/strict-pool.json"

venv/bin/python target-nxp/generate_reverse_weights.py \
  --elf target-nxp-multiversion/nxp-ble.elf \
  --roots target-nxp/relevant_function_pool.txt \
  --output "$MV/merged-pool.json"

HF_HOME=/tmp/qpfuzzer-nxp-experiment/hf-cache \
venv-bm3/bin/python target-nxp/semantic_search_bm3.py \
  --elf target-nxp-multiversion/nxp-ble.elf \
  --output "$MV/semantic_roots.json"

venv/bin/python target-nxp/generate_reverse_weights.py \
  --elf target-nxp-multiversion/nxp-ble.elf \
  --roots "$MV/semantic_roots.json" \
  --output "$MV/merged-semantic.json"
```

Only **1,241 of the 1,304** provided pool names exist in SDK 2.2.0; 63 are
absent. The strict trace denominator is therefore 1,241. The semantic search
selected 213 roots (209 resolved) and expanded to 878 functions.

Run with:

```bash
timeout 300s target/release/hoedur-arm \
  --name KW41Z-SDK-2.2.0 \
  --config target-nxp-multiversion/config.yml \
  --hook target-nxp-multiversion/hook_without_fuzzer.rs \
  --hook "$MV/pool-strict/hook-traces-runmark.rs" \
  --hook "$MV/pool-weights/hook-weights.rs" \
  --log-config /tmp/qpfuzzer-nxp-experiment/precise-log.yml \
  --debug fuzz --statistics \
  --archive-dir "$MV/runs/pool-seed9" \
  --seed "$MV/seed-9.bin"
```

Two seeds per condition, 300 seconds each:

| Condition | Executions | Completions | Fraction | Completions/s | SMP p50 | SMP p90 |
|---|---:|---:|---:|---:|---:|---:|
| unguided | 2,737 | 466 | 17.0% | 1.55 | 246.1 ms | 303.0 ms |
| pool | 1,704 | 399 | 23.5% | 1.33 | 265.1 ms | 317.4 ms |
| semantic | 2,206 | 466 | 21.2% | 1.56 | 246.2 ms | 291.6 ms |

The 2.2.0 target is much slower than `target-nxp`: ~1.3–1.6 completions/s
versus ~11.4–11.7/s, and the first input takes ~320–380 ms to reach
SM_PAIRING_FAILED instead of ~70 ms. It reaches the same protocol sequence, and
all 368 reached strict functions appear in run 1 (368/1,241 = 29.65%). The
pool weights again reduce executions (1,704 vs 2,737) and completions (399 vs
466), so the higher fraction is a denominator effect. Semantic weights match
unguided throughput at ~1.55/s, with a slightly lower p90 but a later first
input; no material improvement.

The coverage figure with circular protocol-state numbers is
`scripts/coverage-nxp-multiversion.pdf`; the 5-minute comparison is
`/tmp/qpfuzzer-nxp-multiversion-experiment/multiversion_five_min_comparison.png`.

## Union denominator: pool ∪ semantic map

The pool-only denominator understates the semantic condition's exposure because
the semantic weights also target functions outside the pool. The comparable
denominator is:

\[
U = P \cup S
\]

where \(P\) is the strict pool and \(S\) is the BGE-M3 semantic weight map.
A union trace hook was generated with:

```bash
python3 - <<'PY'
import json, pathlib
pool = json.load(open("POOL.json"))
sem = json.load(open("SEMANTIC.json"))
union = dict(pool)
for name, value in sem.items():
    union.setdefault(name, value)
pathlib.Path("union.json").write_text(json.dumps(union, indent=2))
PY
# merge-calltraces union.json; add QPFUZZ_RUN to hook-traces.rs
```

Fresh 300 s campaigns with the union trace hook:

| Target | Union | Reached by unguided | Reached by semantic | Union coverage | Semantic map coverage | Pool coverage |
|---|---:|---:|---:|---:|---:|---:|
| target-nxp | 1,573 | 501 | 501 | 31.85% | 305/925 = 32.97% | 389/1,304 = 29.83% |
| SDK 2.2.0 | 1,475 | 463 | 463 | 31.39% | 283/878 = 32.23% | 368/1,241 = 29.65% |

The unguided and semantic sets are identical; the union adds 0 functions. The
pool-weight condition also reaches the same union set.

Union composition:

| Target | Pool-only reached | Semantic-only reached | Overlap reached |
|---|---:|---:|---:|
| target-nxp | 196 / 648 | 112 / 269 | 193 / 656 |
| SDK 2.2.0 | 180 / 597 | 95 / 234 | 188 / 644 |

Semantic-only functions are reached at ~41% in both targets, but the unguided
condition reaches the same functions; the weights do not uniquely unlock them.
The union trace adds logging overhead, so completion throughput is lower than
the strict-trace runs (target-nxp ~9.4–9.6/s; SDK 2.2.0 ~1.4–1.65/s), but the
weight comparison is unchanged.

The union-denominator figure is `scripts/union-pool-semantic-coverage.pdf`.

## Coverage-map helper and saved figures

`scripts/nxp_coverage_map.py` uses `scripts/symbol-analyzer.py:plot_coverage`
with the visual style of `scripts/coverage_plot.pdf`: vertically stacked panels,
black curves, blue numbered milestone dots, internal captions and shared axis
labels. The panels are **A) Random Search** (no weights) and **B) aIRQFuzz**
(semantic weights); no overlaid legend.

Regenerate all figures from the input snapshots saved in this repository:

```bash
venv/bin/python scripts/nxp_coverage_map.py --target target-nxp
venv/bin/python scripts/nxp_coverage_map.py --target target-nxp-multiversion
```

Optional `--work /path/to/experiment` refreshes the saved snapshot from campaign
artifacts. Without it, no temporary-directory artifacts are needed.
`scripts/nxp-coverage-data/` holds source first-hit observations, denominator
maps, protocol milestones and the generated plotting CSVs. Source times are
real elapsed seconds; CSV timestamps adapt them to the legacy minute-based
plotter using uniform microsecond precision.

Main figures (both PDF and PNG):

```text
scripts/coverage-nxp.pdf
scripts/coverage-nxp-multiversion.pdf
```

Both use a tight protocol-progression window and a 0–40% coverage range.
Companion `coverage-*-no-weights-vs-weights-zoom-ms` figures use that same
millisecond window. The window includes all observed numbered protocol states
with enough margin for labels; the complete discovery history may continue
beyond it.

Other views, with matching layout and fonts:

- `coverage-*-no-weights-vs-weights-growth-s.{pdf,png}` — covers the final
  observed function discovery, including the slower late discoveries.
- `coverage-*-no-weights-vs-weights-full-s.{pdf,png}` — full 300-second campaign.
- Individual `coverage-*-no-weights-*` and `coverage-*-weights-*` files use the
  same style as their stacked counterparts.

Numbered blue dots indicate the first observed packet milestone:

Numeric labels use fixed offsets above-left or below-right of each dot. Their
positions do not accumulate horizontal displacement across consecutive markers.

| Number | Milestone |
|---|---|
| 1 | ADV_IND |
| 2 | CONNECT_REQ |
| 3 | LL_VERSION_IND |
| 4 | LL_FEATURE_RSP |
| 5 | LL_LENGTH_RSP |
| 6 | ATT_EXCHANGE_MTU_RSP |
| 7 | SM_PAIRING_FAILED_0x05 |

Milestone rows do not count as additional covered functions. Coverage data and
the previous denominator choices are unchanged: **No Weights** uses the pool
(1,304 target-nxp; 1,241 SDK 2.2.0); **Weights** uses the semantic map (925
target-nxp; 878 SDK 2.2.0). Their percentages therefore use different
denominators. The common union-denominator comparison remains separate:
`scripts/union-pool-semantic-coverage.pdf`.

## RQ5 Zephyr variant: coverage over all BLE protocol functions

`scripts/rq5_zephyr_coverage_map.py` applies the NXP coverage concept to the
existing Zephyr BLE comparison results without rerunning anything. It reuses
`scripts/cmp-qpfuzzer.csv` (aIRQFuzz) and `scripts/cmp-hoedur.csv` (Hoedur)
verbatim; only the denominator changes.

The saved CSVs were normalized by `len(scripts/merged_calltrace.json) = 551`,
the semantic-search map — the same keyword search that generates aIRQFuzz's
weights, hence circular. The variant instead divides by an independent pool of
**877 compiled BLE protocol functions**, built by
`scripts/rq5_zephyr_pool.py` from DWARF compile-unit ownership of
`subsys/bluetooth` (controller + host) in `target-zephyr/zephyr.elf`. The policy
mirrors `target-nxp/generate_relevant_function_pool.py`: exclude app samples,
GATT services, vendor HCI, `bt_str` debug, and inlined generic kernel helpers
(`atomic.h`, `atomic_builtin.h`). No embeddings or weights enter selection.

Observability: the historical trace hook instrumented only the 551-function
semantic map, intersecting the pool in **431** functions; **446** pool functions
were never traced. Reported coverage is therefore a lower bound.

| Method | Reached | Full pool (877) | Observable (431) | Old semantic-map (551) |
|---|---:|---:|---:|---:|
| Hoedur (no weights) | 84 | 9.58% | 19.49% | 20.33% |
| aIRQFuzz (weights) | 107 | 12.20% | 24.83% | 24.86% |

Regenerate (no /tmp dependency for plotting):

```bash
venv/bin/python scripts/rq5_zephyr_coverage_map.py
# rebuild the pool from the ELF (needs pyelftools):
venv/bin/python scripts/rq5_zephyr_pool.py --elftools-path /tmp/qpfuzzer-pyelftools
```

Figures use new names, leaving existing scripts/figures untouched:
`scripts/coverage-rq5-zephyr.pdf` (main, minutes),
`coverage-rq5-zephyr-no-weights-vs-weights-zoom-min.pdf` (6 s window matching
`gen-rq4.sh`), and `-full-s` variants. Panels are **A) Hoedur** / **B) aIRQFuzz**,
reference style (stacked, black curves, blue numbered reference-symbol dots).
Frozen inputs live in `scripts/rq5-zephyr-coverage-data/`.

### Denominator overlay: Relevant Coverage vs Protocol-wide functions coverage

`scripts/rq5_zephyr_denominator_overlay.py` keeps BOTH normalizations on the
same axes (one panel per method) so the denominator effect is visible as
coverage grows:

- **Relevant Coverage** — solid black, reached / 551 (semantic map, the original
  method-derived metric).
- **Protocol-wide functions coverage** — dotted blue, reached / 877 (independent
  all-BLE-protocol pool).

Same first-hit observations; the vertical gap is the denominator effect. The
Relevant Coverage curve sits ~2x above the Protocol-wide curve at every time
point (Hoedur 20.33% vs 9.58%; aIRQFuzz 24.86% vs 12.20%). A single shared legend
sits above the panels so it never obscures curves, dots or captions.

```bash
venv/bin/python scripts/rq5_zephyr_denominator_overlay.py
```

New figures: `scripts/coverage-rq5-zephyr-denominator.pdf` (minutes),
`-zoom-min` (6 s window), `-full-s`. Existing scripts/figures untouched.

### RQ3 variant and RQ eligibility

The overlay applies to any saved result whose firmware has an independent
protocol pool. The BLE pool (877) is specific to `target-zephyr/zephyr.elf`;
the Zigbee firmware has its own pool (2362, see below). Eligibility audit:

| RQ / plot | Inputs | Eligible | Reason |
|---|---|---|---|
| RQ3 (`gen-rq3.sh`) | n1-m-w, new_no_weigths, n3, n4-w, cov-ble-generic | **Yes** | Same Zephyr BLE firmware; 551/284 semantic denominators |
| RQ4 BLE panel (`gen-rq4.sh:6-7`) | cmp-qpfuzzer, cmp-hoedur | **Yes** | Identical inputs to the RQ5 overlay above |
| RQ4 other panels | 6lowpan, contiki, gpstracker, loramac, riotos | **Yes (own pools)** | Per-firmware protocol pools built by `scripts/rq4_<fw>_pool.py` (260/287/53/363/524); see the pool-denominator variants below |
| RQ5 zigbee (`gen-rq5.sh`) | zigbee_3, zigbee_4_truncated | **Yes (own pool)** | Not BLE, but a Zigbee protocol pool is buildable from `scripts/zigbee.elf` |

`scripts/rq3_zephyr_denominator_overlay.py` renders the five RQ3 panels (A–E,
captions matching `coverage_plot.pdf`) with both metrics. Per-panel Relevant
Coverage uses that run's semantic map (551 for A–D, 284 for E); Protocol-wide
always uses the 877 pool.

| Panel | Relevant Coverage | Protocol-wide |
|---|---:|---:|
| A) Random Search | 49.18% | 25.31% |
| B) Directed Search | 48.46% | 25.43% |
| C) Random Search + Timing Model | 48.82% | 25.43% |
| D) Directed Search + Timing Model (aIRQFuzz) | 48.46% | 25.43% |
| E) Directed Search + Timing Model (aIRQFuzz) | 31.34% | 7.41% |

```bash
venv/bin/python scripts/rq3_zephyr_denominator_overlay.py
```

New figures: `scripts/coverage-rq3-zephyr-denominator.pdf` (hours), `-zoom-min`
(10 min), `-full-h`. Frozen snapshot:
`scripts/rq5-zephyr-coverage-data/rq3-target-zephyr.json`. Protocol-wide coverage
is a lower bound (431/877 observable under the 551 map; 221/877 under the 284
map). `new_no_weigths.csv` and `n4-w.csv` share discovery timestamps in the saved
artifacts; they are kept as separate panels to mirror `gen-rq3.sh`.
Y axis 0–60: both metrics fully visible (Relevant peaks ~49% A–D, ~31% E;
protocol-wide ~25%). The single-curve pool variant below uses y max 32.

### RQ3/RQ4 pool-denominator variants (pool-only, original layouts)

`scripts/rq3_zephyr_coverage_map.py`, `scripts/rq4_zephyr_coverage_map.py` and
`scripts/rq4_multi_coverage_map.py` REPLACE the semantic-map denominator with
the independent protocol pool (instead of overlaying both metrics like the
denominator-overlay scripts). Each keeps its ORIGINAL figure layout: RQ3 the
stacked `coverage_plot.pdf` minute axes, RQ4 the square single-axes
`gen-rq4.sh` collapse with both curves overlaid.

- **RQ3**: five panels A–E from `rq3-target-zephyr.json`. Milestones are
  `scripts/symbol-filter.txt` with the original `coverage_plot.pdf` numbering
  `1,3,8,10,12,14,16` (the `gen-rq3.sh --numbers-list`), so dots stay
  cross-referenceable with the published figure; only milestones a run actually
  discovered get dots (A: 5, E: 1). Single figure `coverage-rq3-zephyr.pdf`
  reproducing the original `coverage_plot.pdf` MINUTE axes (A/B 0–185 min,
  C/D 0–61 min, E full-range tail; y ticks 0/10/20/30, y max 32, left captions,
  per-panel line styles): denominator changed to the pool and y max tightened
  to 32 (user-mandated; pool curves peak ~25.4%, so nothing truncates).
  Series order follows the `gen-rq3.sh` argument order (`n4-w.csv` BEFORE
  `n3.csv`); `coverage_plot.pdf` captions are positional, so panel C shows
  n4-w and panel D n3. The frozen snapshot labels series by caption semantics
  (C=n3); `rq3_zephyr_coverage_map.py` reorders by source filename at render
  time. Snapshot and overlay scripts stay untouched.
- **RQ4 BLE**: `target-zephyr.json`, the `cmp-*` inputs shared with the RQ5
  Zephyr variant. Single square figure `coverage-rq4-zephyr.pdf/.png`
  (`plot_coverage(collapse_graphs=True)`): aIRQFuzz black solid + Hoedur blue
  dashed, legend, y label, `symbol-filter.txt` milestone dots numbered
  sequentially per curve (original gen-rq4.sh panel-a mechanism), minutes
  window covering the saved run, y range 0–25%.
- **RQ4 non-BLE** (`scripts/rq4_multi_coverage_map.py`): the five `gen-rq4.sh`
  panels b–f over independent pools built by `scripts/rq4_<fw>_pool.py` (DWARF
  CU ownership; prefix fallback only for DWARF-less protocol stubs): 6lowpan
  260 (SmartConnect uIP/RPL), contiki 287 (Contiki-NG net + BLE-L2CAP),
  gpstracker 53 (OpenTracker app-level GSM/SMS/uplink), loramac 363
  (LoRaMAC-node + sx126x radio/region/soft-SE), riotos 524 (RIOT gnrc stack).
  Single square figure per firmware `coverage-rq4-<fw>.pdf/.png`
  (`plot_coverage(collapse_graphs=True)`): weights black solid + random
  search blue dashed, no legend, no milestone dots (no reference milestone
  list exists for these firmwares), gen-rq4.sh windows AND y ranges
  (3.0/60, 0.5/40, 50/50, 0.6/70, 0.4/50), per-panel ylabel flags.
  GCC clone suffixes (.isra/.part/.constprop/.cold) are stripped on both sides
  when matching CSV/map names to pool keys; numerators count pool instances.

Final protocol-wide coverage: RQ3 25.31/25.43/25.43/25.43/7.41% (A–E); RQ4 BLE
Hoedur 84/877 = 9.58%, aIRQFuzz 107/877 = 12.20%; RQ4 non-BLE (no-weights /
weights): 6lowpan 66/67 of 260 = 25.38/25.77%, contiki 29/28 of 287 =
10.10/9.76%, gpstracker 12/12 of 53 = 22.64%, loramac 99/99 of 363 = 27.27%,
riotos 71/71 of 524 = 13.55%. All lower bounds: observable pool counts
109/260, 100/287, 37/53, 150/363, 171/524 (BLE: 431/877 under the 551 map,
221/877 under the 284 map); untraced counts are printed.

```bash
venv/bin/python scripts/rq3_zephyr_coverage_map.py
venv/bin/python scripts/rq4_zephyr_coverage_map.py
venv/bin/python scripts/rq4_multi_coverage_map.py
```

New figure names only; existing scripts/figures (including the overlays)
untouched. RQ3 renders directly with matplotlib (the original per-panel minute
windows are not expressible via `plot_coverage`); the RQ4 panels reuse
`plot_coverage(collapse_graphs=True)` — the original square single-axes layout
— so the denominator is the only change.

**Exact published-image set** (`scripts/rq4_exact_coverage_map.py` →
`coverage-rq4-exact-{zephyr,6lowpan,contiki,gpstracker,loramac,riotos}.pdf/.png`):
the five non-BLE panels use axis windows extracted from the published PDFs
themselves (tick/spine geometry identical to 0.01 pt, agreeing with the current
gen-rq4.sh). The published `coverage-zephyr.pdf` (2025-11-07 10:56:34) was
rendered with xlim (-0.005, 3200) min -- ticks 0/1,000/2,000/3,000m, curves
ending at the plotter's 1000-min dummy tail ~0.31 of the axis width, right 2/3
empty -- while `gen-rq4.sh` was edited 24 s later (10:56:58) to `--x-lim=0.1`
(a 6-s zoom). The wide published window reads as TRUNCATED (user-reported:
curves stop at ~1/3 width, right 2/3 empty); a full-span window flattens the
early steps into a plateau unlike the original script's output -- both
rejected. The BLE panel now uses the CURRENT gen-rq4.sh window exactly:
xlim (-0.005, 0.1) min, so the blue Hoedur curve is the same rising staircase
as the original (pool steps 6.16/8.55/9.24% at 1/2/5 s vs original semantic
12.7/17.4/19.2%). Confirmed by running gen-rq4.sh itself (published PDFs
backed up and restored; its new output kept in /tmp/rq4-current-output).
Y-axis (user-mandated): each panel's y_lim = its maximum curve value + 5
percentage points (BLE 17.20, 6lowpan 30.77, contiki 15.10, gpstracker 27.64,
loramac 32.27, riotos 18.55), replacing the published fixed y ranges
(25/60/40/50/70/50). Non-BLE x geometry, tickers, dots, and loc="best"
legends stay published-exact (pool curves mid-axis -> upper-right).
BLE deviations: the y-axis label stays the plotter's hardcoded
"Relevant Coverage (%)" (user-mandated for this figure, reverting an earlier
"Coverage (%)" relabel); the legend is pinned loc="lower right" via a scoped
pyplot.legend wrapper in render_ble (restored in finally; symbol-analyzer.py
untouched) -- under the tight y range "best" grazed the black plateau, and
lower-right is the original zoom's legend region. The custom ticker's
1-decimal rounding duplicates the "0.1m" tick label (original-script quirk,
reproduced); the blue dash vector [5.55 2.4], width 1.5, #4470c4 is verified
identical to the published PDF.

### RQ5 Zigbee variant: independent Zigbee protocol pool

Zigbee is not BLE, so the 877 BLE pool does not apply — but the same
denominator-overlay method works with a **Zigbee-specific** independent pool
built from `scripts/zigbee.elf` (identical to `target-zigbee/zigbee.elf`).

`scripts/rq5_zigbee_pool.py` builds **2506 Zigbee protocol functions**. The
firmware is a hybrid, so ownership uses three mechanisms:

- **DWARF CU ownership** (as in the BLE builder) for the open-source parts:
  nrf_802154 radio/MAC driver (748), ZBOSS OSIF (112), compiled ZBOSS
  commissioning/ZCL sources (354).
- **ZBOSS API prefixes** for the precompiled production core (1226), which
  ships no DWARF: `zb_`, `aps_`, `nwk_`, `zdo_`, `mac_`, `bdb_` plus the
  management-entity/service families `apsme_`, `nlme_`, `mlme_`, `mcps_`,
  `brrt_`, `ncp_`, `secur_`, `zgp_` (Green Power), `zboss_`.
- **nrf_802154 prefix** for the precompiled radio service layer/scheduler
  (66: rsch timeslots, SL timers/mutexes/atomics, wifi coex).

Excluded: application samples/utils, debug tracing/dumps/string formatting
(`zb_trace_*`, `*_dump_*`, `*_to_string` — the `bt_str` analogue), inlined
generic kernel/libc helpers, vendor crypto (`CC_*`, mbedtls, kmu), MPSL/RAAL.
No semantic scores or weights enter selection.

Completeness audit: the pool counts protocol functions **regardless of whether
they were deemed "relevant"** by the semantic map — 1428/2506 pool functions
were never instrumented. Residual gap: precompiled static helpers with no
protocol prefix (e.g. `rejoin_the_network`, `construct_aes_nonce`,
`done_with_this_ack`) cannot be attributed without a linker map; all 364
unattributed FUNC symbols are listed in
`scripts/rq5-zigbee-coverage-data/zigbee-unattributed-symbols.json`.

`scripts/rq5_zigbee_denominator_overlay.py` overlays both metrics for the two
`gen-rq5.sh` methods (same saved results, `/1161` semantic map
`merged_calltrace_zigbee.json`):

| Panel | Relevant Coverage (/1161) | Protocol-wide (/2506) |
|---|---:|---:|
| A) aIRQFuzz | 14.56% | 5.99% |
| B) Hoedur | 13.52% | 5.51% |

```bash
venv/bin/python scripts/rq5_zigbee_pool.py --elftools-path /tmp/qpfuzzer-pyelftools
venv/bin/python scripts/rq5_zigbee_denominator_overlay.py
```

New figures: `scripts/coverage-rq5-zigbee-denominator.pdf` (hours), `-zoom-min`
(10 min), `-full-h`. Frozen snapshot:
`scripts/rq5-zigbee-coverage-data/target-zigbee.json`; pool:
`zigbee-protocol-pool.json`. Protocol-wide coverage is a lower bound
(1078/2506 observable under the 1161 map; 1428 untraced). Prefix ownership is
coarser than DWARF CU ownership; it is auditable in the pool JSON (`ownership`
field per function: `dwarf-cu`, `zboss-prefix`, `radio-prefix`).

**Exact published-image variant** (`scripts/rq5_zigbee_exact_coverage_map.py` →
`coverage-rq5-zigbee-exact.pdf/.png`): the published `coverage-zigbee.pdf`
layout with the denominator changed to the pool and the y range tightened
to 0..7 (user-mandated; published was 16.5). Same labels, hour window -0.35..8,
figsize 5x2, fontsize 10, black solid/dashed
curves, "aIRQFuzz"/"Hoedur" legend, "Relevant Coverage (%)" / "Input Search
Time (Hours)" labels, skip_count=1 milestone dots 1/3/5 on aIRQFuzz and 1 on
Hoedur). The original CSVs' Time/Symbol/Hits/Weight are kept verbatim; rows
are filtered to the 2506 pool and Coverage recomputed as running count / 2506:
aIRQFuzz 150 -> 5.99% (old 14.56%), Hoedur 138 -> 5.51% (old 13.52%).
zigbee_4_truncated.csv has a BOM, HH:MM times, and 3 trailing blank rows
(read utf-8-sig; skip empty-Symbol rows when counting). Legend uses the
plotter's loc="best" (data-driven placement under the tightened 0..7 range).

