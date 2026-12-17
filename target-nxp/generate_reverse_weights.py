#!/usr/bin/env python3
"""Generate reverse-callgraph weights for a Binary Ninja ELF.

The caller graph is followed from each root function, with the same policy as
``scripts/symbol-analyzer.py:get_fcn_calls``: root weight 10000, direct callers
5000, deeper caller levels halved.  The output JSON is the contract consumed by
``scripts/symbol-analyzer.py merge-calltraces``.

Example:
    venv/bin/python target-nxp/generate_reverse_weights.py \
        --elf target-nxp/nxp-ble.elf \
        --roots target-nxp/relevant_function_pool.txt \
        --output /tmp/merged-pool.json
"""

import argparse
import json
import math
import os
from collections import Counter, deque
from pathlib import Path

import binaryninja


def read_roots(path: Path) -> list[str]:
    text = path.read_text()
    if path.suffix == ".json":
        data = json.loads(text)
        if isinstance(data, list):
            return [str(item) for item in data]
        if isinstance(data, dict):
            names = []
            for key, value in data.items():
                if (
                    isinstance(value, list)
                    and value
                    and isinstance(value[0], dict)
                    and "name" in value[0]
                ):
                    names.extend(str(item["name"]) for item in value)
                elif isinstance(value, dict) and "name" in value:
                    names.append(str(value["name"]))
                else:
                    names.append(str(key))
            return names
        raise ValueError(f"Unsupported root JSON structure in {path}")

    names = []
    for line in text.splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        if "\t" in line:
            fields = line.split("\t")
            if len(fields) >= 4:
                names.append(fields[3])
        else:
            names.append(line)
    return names


def weight_for_distance(distance: int, initial_weight: int) -> int:
    if distance == 0:
        return initial_weight
    return math.ceil(initial_weight / (2 ** max(distance - 1, 1)))


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--elf", type=Path, required=True)
    parser.add_argument(
        "--roots",
        type=Path,
        required=True,
        help="Function-name list: one per line, TSV (name in column 4), or JSON.",
    )
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--depth-limit", type=int, default=15)
    parser.add_argument("--initial-weight", type=int, default=10000)
    parser.add_argument(
        "--strict",
        action="store_true",
        help="Emit only resolved root functions; do not expand callers (trace map).",
    )
    args = parser.parse_args()

    roots = list(dict.fromkeys(read_roots(args.roots)))
    print(f"roots: {len(roots)}", flush=True)

    os.environ["BN_DISABLE_USER_SETTINGS"] = "True"
    os.environ["BN_DISABLE_USER_PLUGINS"] = "True"
    os.environ["BN_DISABLE_REPOSITORY_PLUGINS"] = "True"
    binaryninja.set_worker_thread_count(os.cpu_count() or 1)
    binaryninja.disable_default_log()

    max_distance = args.depth_limit + 1
    with binaryninja.load(str(args.elf), update_analysis=True) as bv:
        name_to_addr: dict[str, int] = {}
        adjacency: dict[int, list[int]] = {}
        for func in bv.functions:
            name_to_addr.setdefault(func.name, func.start)
            adjacency.setdefault(func.start, [])
            adjacency[func.start].extend(caller.start for caller in func.callers)

        addr_to_name = {addr: name for name, addr in name_to_addr.items()}
        resolved = []
        missing = []
        for name in roots:
            addr = name_to_addr.get(name)
            if addr is None:
                missing.append(name)
            else:
                resolved.append((name, addr))
        print(f"resolved: {len(resolved)} missing: {len(missing)}", flush=True)
        if missing:
            print(f"missing roots: {missing}", flush=True)

        merged: dict[str, list] = {}
        if args.strict:
            for name, addr in resolved:
                merged[name] = [0, args.initial_weight, f"0x{addr:08x}"]
        else:
            for _root, root_addr in resolved:
                distances = {root_addr: 0}
                queue = deque([root_addr])
                while queue:
                    addr = queue.popleft()
                    distance = distances[addr]
                    if distance >= max_distance:
                        continue
                    for caller_addr in adjacency.get(addr, []):
                        if caller_addr not in distances:
                            distances[caller_addr] = distance + 1
                            queue.append(caller_addr)

                for addr, distance in distances.items():
                    name = addr_to_name.get(addr)
                    if name is None:
                        continue
                    weight = weight_for_distance(distance, args.initial_weight)
                    if name not in merged:
                        merged[name] = [distance, weight, f"0x{addr:08x}"]
                    elif weight > merged[name][1]:
                        merged[name][1] = weight

    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(merged, indent=2) + "\n")
    distribution = Counter(value[1] for value in merged.values())
    print(f"expanded functions: {len(merged)}", flush=True)
    print(f"weight distribution: {dict(sorted(distribution.items(), reverse=True))}", flush=True)
    print(f"weight sum: {sum(value[1] for value in merged.values())}", flush=True)
    print(f"wrote {args.output}", flush=True)


if __name__ == "__main__":
    main()
