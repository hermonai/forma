#!/usr/bin/env python3
"""Evaluate bounded design alternatives against a FORMA brief without saving a design."""
import argparse
from decimal import Decimal
import hashlib
import itertools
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


def expand_grid(grid):
    """Bound the product before expanding, with stable names independent of key order."""
    if not isinstance(grid, dict) or not 1 <= len(grid) <= 16:
        raise ValueError("a grid needs 1 to 16 parameters")
    names = sorted(grid)
    count = 1
    for key in names:
        values = grid[key]
        if (not isinstance(values, list) or not values or not all(isinstance(v, str) for v in values)
                or len(values) != len(set(values))):
            raise ValueError(f"grid parameter {key} needs distinct expression strings")
        count *= len(values)
        if count > 32:
            raise ValueError("grid exceeds 32 combinations")
    product = itertools.product(*(grid[key] for key in names))
    return {f"trial-{i:02d}": dict(zip(names, row)) for i, row in enumerate(product, 1)}


def objectives(limits, options):
    if not isinstance(limits, dict) or not 1 <= len(options) <= 6:
        raise ValueError("give a brief and 1 to 6 objectives")
    seen = set()
    result = []
    for action, selector in options:
        name, sep, key = selector.rpartition("/")
        if sep and not name:
            raise ValueError("empty body name in objective")
        scope = limits
        if name:
            bodies = limits.get("bodies")
            if not isinstance(bodies, list):
                raise ValueError(f"{selector} needs a bodies array in the brief")
            scope = next((b for b in bodies if isinstance(b, dict) and b.get("name") == name), {})
        if not isinstance(scope.get(key), dict):
            raise ValueError(f"{selector} must name a numeric limit in the brief")
        field = "margin" if action == "maximize-margin" else "observed"
        identity = (name, key, field)
        if identity in seen:
            raise ValueError(f"repeated or conflicting objective for {selector}")
        seen.add(identity)
        result.append({"body": name or None, "metric": key, "field": field,
                       "direction": "minimize" if action == "minimize" else "maximize"})
    return result


def read_value(report, goal):
    scope = report
    if goal["body"]:
        scope = next(b for b in report["bodies"] if b["name"] == goal["body"])
    check = next(c for c in scope["checks"] if c["metric"] == goal["metric"])
    value = check[goal["field"]]
    if value is not None and (type(value) not in (int, float) or not math.isfinite(value)):
        raise ValueError("invalid objective value")
    if report["status"] == "pass" and (value is None or check["status"] != "pass"):
        raise ValueError("missing evidence for a passing objective")
    return value


def evaluate(cli, design, brief, overrides, goals):
    args = [cli, "inspect", str(design), "--requirements", str(brief)]
    for key, expression in sorted(overrides.items()):
        args.extend(["--param", f"{key}={expression}"])
    run = subprocess.run(args, stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=180)
    try:
        report = json.loads(run.stdout)["requirements"]
        if report["schema"] != "forma.requirements/1" or report["status"] not in ("pass", "fail", "review"):
            raise ValueError("unexpected report format")
        values = [read_value(report, goal) for goal in goals]
    except (KeyError, TypeError, StopIteration, ValueError) as error:
        detail = run.stderr.strip()[-600:] or "use a FORMA CLI with --requirements"
        raise ValueError(f"no usable evidence for {overrides}: {detail}") from error
    if run.returncode != (0 if report["status"] == "pass" else 1):
        raise ValueError(f"exit status and report disagree for {overrides}")
    return {"parameters": overrides, "values": values, "evidence": report}


def compare(rows, goals):
    """Minimize signed scores per objective. Never add quantities with unlike units."""
    scores = {}
    for name, row in rows.items():
        row["delta_from_baseline"] = [
            v - b if v is not None and b is not None else None
            for v, b in zip(row["values"], rows["baseline"]["values"], strict=True)
        ]
        if row["evidence"]["status"] == "pass":
            scores[name] = [v if goal["direction"] == "minimize" else -v
                            for v, goal in zip(row["values"], goals, strict=True)]

    def dominates(left, right):
        return left != right and all(x <= y for x, y in zip(left, right, strict=True))

    frontier = []
    for name, score in scores.items():
        better = [other for other, trial in scores.items() if dominates(trial, score)]
        rows[name]["dominated_by"] = better
        if not better:
            frontier.append(name)
    # An input-order tie break keeps the original single-objective behaviour.
    single = len(goals) == 1
    pick = frontier[0] if frontier and (single or len(frontier) == 1) else None
    result = {"schema": "forma.trade-study/1", "objectives": goals, "frontier": frontier,
              "recommendation": pick, "order": list(rows), "alternatives": rows}
    if single:
        result["ranked"] = sorted(scores, key=scores.get)
        goal = goals[0]
        if not goal["body"] and goal["field"] == "observed" and goal["direction"] == "minimize":
            result.update(schema="forma.study/1", minimize=goal["metric"])
            for row in rows.values():
                row["observed"] = row["values"][0]
    return result


def refinement(spec):
    """The two trial endpoints and every midpoint are explicit millimetre expressions."""
    keys = {"parameter", "lower_mm", "upper_mm", "resolution_mm", "max_trials"}
    if not isinstance(spec, dict) or set(spec) != keys:
        raise ValueError("refinement needs exactly " + ", ".join(sorted(keys)))
    name, budget = spec["parameter"], spec["max_trials"]
    if not isinstance(name, str) or not name.isidentifier() or type(budget) is not int or not 2 <= budget <= 32:
        raise ValueError("use a parameter name and a whole max_trials from 2 to 32")
    bounds = [spec[k] for k in ("lower_mm", "upper_mm", "resolution_mm")]
    if any(type(v) not in (float, int) or not math.isfinite(v) or abs(v) > 1e9 for v in bounds):
        raise ValueError("refinement needs finite dimensions within ±1e9 mm")
    low, high, resolution = map(lambda x: Decimal(str(x)), bounds)
    if not low < high or resolution <= 0:
        raise ValueError("refinement needs lower_mm < upper_mm and a positive resolution_mm")
    return name, low, high, resolution, budget


def decisive(report):
    # A measured failure can coexist with an unresolved body or region. Never use it as
    # evidence for which side of an interval to discard.
    if report["status"] == "review" or report["blockers"] or report["warning_count"]:
        return False
    if any(c["status"] == "unknown" for c in report["checks"]):
        return False
    for body in report.get("bodies", []):
        if body["matches"] != 1 or (body["material"] and body["material"]["status"] == "review"):
            return False
        if any(c["status"] == "unknown" for c in body["checks"]):
            return False
    return all(region["status"] == "pass" for region in report.get("keep_out", []))


def refine(plan, rows, inspect):
    """Bisect one observed pass/fail transition. No inference outside the sampled interval."""
    name, low, high, resolution, budget = plan
    samples = []

    def sample(value):
        label = f"trial-{len(samples) + 1:02d}"
        row = inspect({name: f"{value:f} mm"})
        rows[label] = row
        samples.append(label)
        report = row["evidence"]
        return report["status"] if decisive(report) else "review"

    left, right = sample(low), sample(high)
    if "review" in (left, right):
        stop = "review"
    elif left == right:
        stop = "unbracketed"
    else:
        while high - low > resolution:
            if len(samples) >= budget:
                stop = "budget"
                break
            mid = (low + high) / 2
            if not float(low) < float(mid) < float(high):
                stop = "precision"
                break
            status = sample(mid)
            if status == "review":
                stop = "review"
                break
            if status == left:
                low = mid
            else:
                high = mid
        else:
            stop = "resolution"
    return {"parameter": name, "resolution_mm": float(resolution), "max_trials": budget,
            "samples": samples, "stop": stop, "interval_mm": [float(low), float(high)],
            "endpoint_status": [left, right]}


def validate_variants(variants):
    if not isinstance(variants, dict) or not 1 <= len(variants) <= 32 or "baseline" in variants:
        raise ValueError("provide 1 to 32 named alternatives, reserving baseline")
    for name, params in variants.items():
        if not name.strip() or not isinstance(params, dict) or not 1 <= len(params) <= 16:
            raise ValueError("each named alternative needs 1 to 16 parameter expressions")
        if any(not k.isidentifier() or not isinstance(v, str) or not v.strip() or len(v) > 256 for k, v in params.items()):
            raise ValueError(f"invalid parameter name or expression in {name}")


def study(cli, design, limits, variants, goals, plan=None):
    if design.suffix.lower() not in {".sc", ".scprt", ".scasm"}:
        raise ValueError("use a saved FORMA design, not an executable recipe")
    if plan is None:
        validate_variants(variants)
    original = digest(design)
    with tempfile.TemporaryDirectory(prefix="forma-study-") as folder:
        brief = Path(folder) / "limits.json"
        brief.write_text(json.dumps(limits, allow_nan=False), encoding="utf-8")

        def inspect(params):
            return evaluate(cli, design, brief, params, goals)

        rows = {"baseline": inspect({})}
        if plan is None:
            rows.update((name, inspect(params)) for name, params in variants.items())
        else:
            search = refine(plan, rows, inspect)
    if digest(design) != original:
        raise ValueError("input changed during study, discard the comparison")
    result = {**compare(rows, goals), "design_sha256": original}
    if plan is not None:
        result.update(schema="forma.trade-study/1", search=search)
    return result


def write_review(path, result):
    """Embed data as inert JSON. Expressions and names are always displayed as text."""
    template = Path(__file__).with_name("forma-study.html").read_text(encoding="utf-8")
    payload = json.dumps(result, allow_nan=False).replace("<", r"\u003c")
    with path.open("x", encoding="utf-8") as file:
        file.write(template.replace("<!--STUDY_DATA-->", payload))


class Goal(argparse.Action):
    def __call__(self, parser, namespace, values, option_string=None):
        namespace.goals.append((option_string.removeprefix("--"), values))


def main():
    parser = argparse.ArgumentParser(description=__doc__, allow_abbrev=False)
    parser.add_argument("design", type=Path)
    parser.add_argument("requirements", type=Path)
    parser.add_argument("variants", type=Path)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--refine", action="store_true", help="bisect a measured pass/fail transition using the supplied search bounds")
    mode.add_argument("--grid", action="store_true", help="expand parameter lists in variants into up to 32 combinations")
    parser.set_defaults(goals=[])
    for option in ["minimize", "maximize", "maximize-margin"]:
        parser.add_argument(f"--{option}", action=Goal, dest="goals", metavar="METRIC",
                            help="checked metric, optionally prefixed with BodyName/ (repeat for trade-offs)")
    parser.add_argument("--review-html", type=Path, help="create a standalone, read-only comparison in a new HTML file")
    parser.add_argument("--cli", default=os.getenv("FORMA_CLI", "forma"))
    args = parser.parse_args()
    try:
        limits, variants = load(args.requirements), load(args.variants)
        goals = objectives(limits, args.goals)
        result = study(args.cli, args.design.resolve(strict=True), limits,
                       expand_grid(variants) if args.grid else variants, goals,
                       refinement(variants) if args.refine else None)
        if args.review_html:
            write_review(args.review_html, result)
        print(json.dumps(result, indent=2, allow_nan=False))
        return 0 if result["frontier"] else 1
    except (ValueError, OSError, subprocess.TimeoutExpired, RecursionError, OverflowError) as error:
        print(f"Study stopped: {error}", file=sys.stderr)
        return 2


if __name__ == "__main__":
    sys.exit(main())
