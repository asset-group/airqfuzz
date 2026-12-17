#!/usr/bin/env python3
"""Select firmware functions by BGE-M3 semantic search over symbol names.

This is the embedding-local equivalent of the Zephyr ``search-calltrace``
queries.  It uses the same twelve keyword queries as ``gen-ble-weigths.sh`` and
writes the top-N matching function names for each query.  The output is consumed
by ``target-nxp/generate_reverse_weights.py``.

Run with the isolated BGE-M3 environment:
    venv-bm3/bin/python target-nxp/semantic_search_bm3.py \
        --elf target-nxp/nxp-ble.elf \
        --output /tmp/semantic_roots.json
"""

import argparse
import json
import subprocess
from pathlib import Path

import numpy as np
from sentence_transformers import SentenceTransformer

ZEPHYR_KEYWORDS = [
    "smp pairing",
    "att message",
    "gatt message",
    "l2cap message",
    "link layer message",
    "bluetooth advertisement indication",
    "bluetooth scan response",
    "bluetooth gap profile",
    "bluetooth radio phy transmit",
    "bluetooth radio phy receive",
    "bluetooth radio interrupt",
    "bluetooth radio handling",
]


def read_function_names(elf: Path) -> list[str]:
    output = subprocess.check_output(
        ["nm", "-C", "--defined-only", str(elf)], text=True
    )
    names = []
    seen = set()
    for line in output.splitlines():
        fields = line.split()
        if len(fields) < 3 or fields[1] not in {"T", "t"}:
            continue
        name = fields[2]
        if not name or name.startswith("$") or name in seen:
            continue
        seen.add(name)
        names.append(name)
    return names


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--elf", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--names-output", type=Path, default=None)
    parser.add_argument("--top-n", type=int, default=20)
    parser.add_argument("--batch-size", type=int, default=32)
    parser.add_argument(
        "--model", default="BAAI/bge-m3", help="SentenceTransformer model name"
    )
    parser.add_argument(
        "--keywords",
        nargs="*",
        default=ZEPHYR_KEYWORDS,
        help="Keyword queries; defaults to the Zephyr gen-ble-weigths.sh set.",
    )
    args = parser.parse_args()

    names = read_function_names(args.elf)
    print(f"functions: {len(names)}", flush=True)
    if args.names_output:
        args.names_output.parent.mkdir(parents=True, exist_ok=True)
        args.names_output.write_text("\n".join(names) + "\n")

    model = SentenceTransformer(args.model, device="cpu")
    name_emb = model.encode(
        names,
        batch_size=args.batch_size,
        normalize_embeddings=True,
        show_progress_bar=True,
        convert_to_numpy=True,
    )
    keyword_emb = model.encode(
        args.keywords,
        batch_size=args.batch_size,
        normalize_embeddings=True,
        convert_to_numpy=True,
    )
    scores = name_emb @ keyword_emb.T

    roots = {}
    for index, keyword in enumerate(args.keywords):
        order = np.argsort(-scores[:, index])[: args.top_n]
        roots[keyword] = [
            {"name": names[item], "score": float(scores[item, index])}
            for item in order
        ]
        print(f"\n{keyword}:", flush=True)
        for item in roots[keyword][:5]:
            print(f"  {item['score']:.4f}  {item['name']}", flush=True)

    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(roots, indent=2) + "\n")
    unique = {item["name"] for items in roots.values() for item in items}
    print(f"\nunique semantic roots: {len(unique)}", flush=True)
    print(f"wrote {args.output}", flush=True)


if __name__ == "__main__":
    main()
