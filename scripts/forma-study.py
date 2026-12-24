#!/usr/bin/env python3
"""Evaluate bounded design alternatives against a FORMA brief without saving a design."""
import argparse
import hashlib
import json
import math
import os
from pathlib import Path
import subprocess
import sys
import tempfile


def load(path):
    def unique(items):
        result = {}
        for key, value in items:
            if key in result:
                raise ValueError(f"duplicate key {key} in {path}")
            result[key] = value
        return result
    with path.open("rb") as file:
        data = file.read(65537)
    if len(data) > 65536:
        raise ValueError(f"{path} exceeds 64 KiB")
    return json.loads(data, object_pairs_hook=unique)


def digest(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def evaluate(cli, design, brief, overrides, objective):
    args = [cli, "inspect", str(design), "--requirements", str(brief)]
    for key, expression in sorted(overrides.items()):
        args.extend(["--param", f"{key}={expression}"])
    run = subprocess.run(args, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=180)
    try:
        inspection = json.loads(run.stdout)
        report = inspection["requirements"]
        if report["schema"] != "forma.requirements/1":
            raise ValueError("unexpected report format")
        check = next(c for c in report["checks"] if c["metric"] == objective)
    except (KeyError, TypeError, StopIteration, ValueError) as error:
        detail = run.stderr.strip()[-600:] or "use a FORMA CLI with --requirements"
        raise ValueError(f"no usable evidence for {overrides}: {detail}") from error
    if (report["status"] == "pass") != (run.returncode == 0):
        raise ValueError(f"exit status and report disagree for {overrides}")
    actual = check["observed"]
    if report["status"] == "pass" and (actual is None or not math.isfinite(actual)):
        raise ValueError("missing objective value")
    return {"parameters": overrides, "observed": actual, "evidence": report}


def study(cli, design, limits, variants, objective):
    if design.suffix.lower() not in {".sc", ".scprt", ".scasm"}:
        raise ValueError("use a saved FORMA design, not an executable recipe")
    if not isinstance(limits, dict) or objective not in limits:
        raise ValueError("--minimize must name a metric in the requirements file")
    if not isinstance(variants, dict) or not 1 <= len(variants) <= 32 or "baseline" in variants:
        raise ValueError("provide 1 to 32 named alternatives, reserving baseline")
    for name, params in variants.items():
        if not name.strip() or not isinstance(params, dict) or not 1 <= len(params) <= 16:
            raise ValueError("each named alternative needs 1 to 16 parameter expressions")
        if any(not k.isidentifier() or not isinstance(v, str) or not v.strip() or len(v) > 256 for k, v in params.items()):
            raise ValueError(f"invalid parameter name or expression in {name}")
    original = digest(design)
    with tempfile.TemporaryDirectory(prefix="forma-study-") as folder:
        brief = Path(folder) / "limits.json"
        brief.write_text(json.dumps(limits, allow_nan=False), encoding="utf-8")
        rows = {name: evaluate(cli, design, brief, params, objective)
                for name, params in {"baseline": {}, **variants}.items()}
    if digest(design) != original:
        raise ValueError("input changed during study, discard the comparison")
    eligible = [name for name, row in rows.items() if row["evidence"]["status"] == "pass"]
    ranked = sorted(eligible, key=lambda name: rows[name]["observed"])
    return {"schema": "forma.study/1", "design_sha256": original, "minimize": objective,
            "ranked": ranked, "recommendation": ranked[0] if ranked else None, "alternatives": rows}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("design", type=Path)
    parser.add_argument("requirements", type=Path)
    parser.add_argument("variants", type=Path)
    parser.add_argument("--minimize", required=True)
    parser.add_argument("--cli", default=os.getenv("FORMA_CLI", "forma"))
    args = parser.parse_args()
    try:
        result = study(args.cli, args.design.resolve(strict=True), load(args.requirements),
                       load(args.variants), args.minimize)
        print(json.dumps(result, indent=2, allow_nan=False))
        return 0 if result["ranked"] else 1
    except (ValueError, OSError, subprocess.TimeoutExpired) as error:
        print(f"Study stopped: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
