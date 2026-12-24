#!/usr/bin/env python3
"""Compare two local CLI builds on one fixture set. Never write over a source design."""
import argparse
import concurrent.futures
import json
import math
from pathlib import Path
import subprocess

ROOT = Path(__file__).resolve().parents[1]


def require(condition, detail):
    if not condition:
        raise RuntimeError(detail)


def command(exe, *args, check=True):
    proc = subprocess.run([exe, *args], cwd=ROOT, text=True, capture_output=True, timeout=300)
    if check and proc.returncode:
        raise RuntimeError(f"{args}: {proc.stderr[-600:]}")
    return proc


def query(exe, *args):
    return json.loads(command(exe, *args).stdout)


def mcp(exe, review, *options):
    """Exercise real stdio negotiation and verify a read does not move the revision."""
    proc = subprocess.Popen([exe, "mcp", "--headless", *options], text=True, cwd=ROOT,
                            stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    def send(data):
        proc.stdin.write(json.dumps({"jsonrpc": "2.0", **data}) + "\n")
        proc.stdin.flush()

    def rpc(number, method, **params):
        send({"id": number, "method": method, "params": params})
        for line in proc.stdout:
            msg = json.loads(line)
            if msg.get("id") == number:
                require("result" in msg, msg.get("error"))
                return msg["result"]
        raise RuntimeError("MCP server closed before replying")

    try:
        hello = rpc(1, "initialize", protocolVersion="2025-06-18", capabilities={},
                    clientInfo={"name": "fork-check", "version": "1"})
        send({"method": "notifications/initialized"})
        tools = rpc(2, "tools/list")["tools"]
        resources = rpc(3, "resources/list")["resources"]
        prompts = rpc(4, "prompts/list")["prompts"]
        rpc(5, "resources/read", uri="forma://design" if review else "solidcraft://design")
        templates = rpc(8, "resources/templates/list")["resourceTemplates"]
        if review:
            require(hello["serverInfo"]["name"] == "forma", "Unexpected server identity")
            rpc(9, "resources/read", uri="solidcraft://design")
            require(all(row["uri"].startswith("forma://") for row in resources), "Unexpected resource scheme")
            require(all(row["uriTemplate"].startswith("forma://") for row in templates), "Unexpected template")
            records = []
            for number in (6, 7):
                item = rpc(number, "resources/read", uri="forma://review")["contents"][0]
                record = json.loads(item["text"])
                require(record["schema"] == "forma.review/1", "Review schema")
                require(record["validation"]["revision_unchanged"], "Document changed")
                require("selection" in record and "inspection" in record, "Incomplete review")
                records.append((record["document_id"], record["revision"]))
            require(records[0] == records[1], "Review mutated the document")
        return {"server": hello["serverInfo"], "tools": tools, "resources": resources, "prompts": prompts, "templates": templates}
    finally:
        proc.stdin.close()
        try:
            proc.wait(timeout=8)
        except subprocess.TimeoutExpired:
            proc.terminate()
            proc.wait(timeout=5)


def examples(exe, out):
    reports = {}
    recipes = sorted((ROOT / "examples/acceptance").glob("*.json"))
    recipes.append(ROOT / "examples/chebyshev-motion-trace.json")
    for recipe in recipes:
        design = out / (recipe.stem + ".sc")
        proc = command(exe, "run", recipe, "--save", design, check=False)
        if proc.returncode:
            reports[recipe.name] = {"exit": proc.returncode, "error": proc.stderr[-500:]}
            print(recipe.name, "failed", proc.returncode, flush=True)
        else:
            reports[recipe.name] = query(exe, "eval", design, "--allow-errors")
            print(recipe.name, "reopened", flush=True)
    return reports


def capture(exe, out, review):
    out.mkdir(exist_ok=True, parents=True)
    def save(name, obj):
        (out / (name + ".json")).write_text(json.dumps(obj, sort_keys=True, indent=2) + "\n")
    save("commands", query(exe, "commands", "--schemas"))
    save("mcp", mcp(exe, review))
    save("all-tools", mcp(exe, False, "--all-tools"))
    save("conjure", mcp(exe, False, "--conjure"))
    print(exe, "registry and MCP recorded", flush=True)
    cases = sorted(p.parent.relative_to(ROOT) for p in (ROOT / "tests/oracle").glob("*/recipe.json"))
    def replay(batch):
        return json.loads(command(exe, "oracle", "--json", *batch, check=False).stdout)
    with concurrent.futures.ThreadPoolExecutor(max_workers=3) as pool:
        results = [r for batch in pool.map(replay, [cases[i::3] for i in range(3)]) for r in batch]
        require(len(results) == len(cases) > 0, "Incomplete oracle results")
        save("oracle", {r["case"]: r for r in results})
    print(exe, len(results), "reference cases recorded", flush=True)
    corpus = ROOT / "apps/forma-cli/tests/corpus"
    designs = sorted(corpus.glob("*.solidcraft"))
    require(designs, "Missing native document corpus")
    save("legacy", {file.name: query(exe, "eval", file, "--allow-errors") for file in designs})
    save("examples", examples(exe, out))
    script = ROOT / "examples/bracket.json"
    command(exe, "run", script, "--save", out / "bracket.sc", "--out", out / "bracket.step")
    command(exe, "snapshot", out / "bracket.sc", "--out", out / "bracket.png")
    for suffix in ("sc", "step"):
        save(suffix, query(exe, "eval", out / ("bracket." + suffix)))
    print(exe, len(designs), "legacy projects plus .sc, STEP and snapshot recorded", flush=True)


def numbers(obj):
    if isinstance(obj, dict):
        return {k: numbers(v) for k, v in obj.items() if k not in {"ms", "elapsed_ms", "duration_ms", "timestamp"}}
    if isinstance(obj, list):
        return [numbers(v) for v in obj]
    if isinstance(obj, (float, int)):
        return obj
    return None


def compare_recipes(original, exe, out):
    """Exercise regression and manual recipes with both builds on identical inputs."""
    recipes = sorted((ROOT / "docs/book/scripts").glob("*.json"))
    recipes += sorted((ROOT / "examples/regressions").rglob("*.json"))
    reports = {}

    def run(program, recipe, dest):
        proc = command(program, "run", recipe, "--save", dest, check=False)
        if proc.returncode:
            return {"exit": proc.returncode, "error": proc.stderr[-500:]}
        return query(program, "eval", dest, "--allow-errors")

    folder = out / "recipes"
    folder.mkdir()
    failures = []
    for index, recipe in enumerate(recipes):
        commands = json.loads(recipe.read_text()).get("commands", [])
        if not commands:
            continue
        key = str(recipe.relative_to(ROOT))
        old = run(original, recipe, folder / f"{index}-original.sc")
        new = run(exe, recipe, folder / f"{index}-forma.sc")
        statuses = []
        for report in (old, new):
            errors = [op["error"] for op in report.get("timeline", []) if op.get("error")]
            statuses.append((report.get("exit", 0), errors))
        matched = (statuses[0] == statuses[1] and numbers(old) == numbers(new)
                   and old.get("error") == new.get("error"))
        passed = matched and statuses[0] == (0, [])
        reports[key] = {"matched": matched, "passed": passed, "original": old, "forma": new}
        if not matched:
            failures.append(key)
        if not passed:
            print(key, "review required", statuses, flush=True)
    (out / "recipes.json").write_text(json.dumps(reports, indent=2, sort_keys=True))
    require(reports and not failures, f"Recipe differences: {failures}")
    print(sum(report["passed"] for report in reports.values()), "clean recipe pairs of", len(reports))


def check_exchange_axes(original, exe, before, after):
    """Test both STEP/IGES import paths against fresh exports without writing to the baseline."""
    for producer, writer, capture_dir in (("SolidCraft", original, before), ("FORMA", exe, after)):
        iges = after / f"bracket-{producer.lower()}.igs"
        command(writer, "run", ROOT / "examples/bracket.json", "--out", iges)
        for model in (capture_dir / "bracket.step", iges):
            for reader in ("forma", "solidcraft", "cadmpeg"):
                params = json.dumps({"path": str(model), "reader": reader})
                for action in ("file.insert_step", "doc.open"):
                    report = query(exe, "exec", action, params)
                    actual = tuple(report.get(key) for key in ("system", "exporter", "exporter_up"))
                    require(actual == (producer, producer, "z"),
                            f"{model} {reader} {action} expected {producer} Z-up, got {actual}")
        print(producer, "STEP and IGES producer and Z-up verified for both readers on open and insert")


def check_exchange_names(exe, out):
    """Round trip the current selectors and the older native alias on an editable bracket."""
    expected = json.loads((out / "sc.json").read_text())["total"]["volume_mm3"]
    source = out / "bracket.sc"
    for suffix in ("step", "igs"):
        for name in ("forma", "solidcraft", "cadmpeg"):
            target = out / f"writer-{name}.{suffix}"
            recipe = out / f"export-{name}-{suffix}.json"
            recipe.write_text(json.dumps({"commands": [
                {"command": "file.export", "params": {"path": str(target), "writer": name}}
            ]}))
            command(exe, "run", recipe, "--in", source)
            report = query(exe, "inspect", target)
            require(report["body_count"] == 1, f"Unexpected body count for {target}")
            require(math.isclose(report["total"]["volume_mm3"], expected, rel_tol=1e-7),
                    f"Volume changed during {suffix} export with {name}")
    print("STEP and IGES writer options and native alias preserved the bracket volume")


def compare(before, after, exe, original=None):
    def pair(key):
        return [json.loads((d / (key + ".json")).read_text()) for d in (before, after)]
    old, new = pair("commands")
    def by_id(rows):
        return {r["id"]: r for r in rows}
    a, b = by_id(old), by_id(new)
    require(len(a) == len(old) and len(b) == len(new), "Duplicate command ID")
    require(a.keys() == b.keys(), sorted(a.keys() ^ b.keys()))
    print(len(a), "command IDs match")
    readers = b["doc.open"]["input"]["$defs"]["ReaderParam"]["enum"]
    writers = [item["const"] for item in b["file.export"]["input"]["$defs"]["ExportWriter"]["oneOf"]]
    require(readers == writers == ["forma", "cadmpeg"], "Unexpected native exchange selector")
    check_exchange_names(exe, after)
    def contract(value):
        """Ignore prose and translate only the historical exchange selector."""
        if isinstance(value, dict) and value.get("const") == "solidcraft" and value.get("type") == "string":
            value = {**value, "const": "forma"}
        if value == ["solidcraft", "cadmpeg"]:
            return ["forma", "cadmpeg"]
        if isinstance(value, list):
            return [contract(item) for item in value]
        if isinstance(value, dict):
            return {k: ({name: contract(spec) for name, spec in v.items()}
                        if k == "properties" and isinstance(v, dict) else contract(v))
                    for k, v in value.items() if k not in {"description", "title", "examples", "$comment"}}
        return value

    for key in a:
        for field in ("planned", "input", "output"):
            require(contract(a[key].get(field)) == contract(b[key].get(field)), f"{key} {field} changed")
    print("Command contracts match after the native exchange selector rename")
    old, new = pair("mcp")
    for kind, key in (("tools", "name"), ("prompts", "name"), ("resources", "uri"), ("templates", "uriTemplate")):
        names = {x[key].replace("solidcraft://", "forma://", 1) for x in old[kind]}
        require(names <= {x[key] for x in new[kind]}, f"Missing {kind}")
        print(len(names), kind, "retained")
    for mode in ("mcp", "all-tools", "conjure"):
        old, new = pair(mode)
        previous = {x["name"]: x for x in old["tools"]}
        current = {x["name"]: x for x in new["tools"]}
        require(previous.keys() <= current.keys(), f"Missing tools in {mode}")
        require(current["check_requirements"]["annotations"]["readOnlyHint"] is True,
                f"Missing read-only requirements tool in {mode}")
        for name, tool in previous.items():
            for field in ("inputSchema", "outputSchema", "annotations"):
                require(contract(tool.get(field)) == contract(current[name].get(field)), f"{name} {field} changed")
        print(mode, len(previous), "MCP tool contracts match")
    old, new = pair("oracle")
    require(old.keys() == new.keys(), "Different reference cases")
    for key in old:
        require(old[key]["pass"] == new[key]["pass"], key)
        require(old[key].get("checks") == new[key].get("checks"), key + " numeric checks changed")
    print(len(old), "reference case outcomes compared")
    print("Baseline cases still failing:", [name for name in old if not new[name]["pass"]])
    for key in ("legacy", "sc", "step", "examples"):
        old, new = pair(key)
        require(numbers(old) == numbers(new), f"{key} measurements differ")
        if key in ("legacy", "examples"):
            for name, report in new.items():
                require("exit" not in report, f"{name} did not reopen")
                def errors(record):
                    return [x.get("error") for x in record["timeline"] if x.get("error")]
                require(errors(old[name]) == errors(report), f"{name} rebuild errors differ")
                if errors(report):
                    print(name, len(errors(report)), "existing feature errors")
        print(key, "numeric reports match")
    def cross_read(reader, source):
        for suffix in ("sc", "step"):
            report = query(reader, "eval", source / ("bracket." + suffix))
            require(numbers(report) == numbers(json.loads((source / (suffix + ".json")).read_text())),
                    f"{reader} disagrees with {source} on the {suffix} bracket")
        samples = json.loads((source / "examples.json").read_text())
        for name, expected in samples.items():
            model = source / Path(name).with_suffix(".sc").name
            require(numbers(query(reader, "eval", model)) == numbers(expected), f"Cross-read failed for {model}")
        print(reader, "cross-read", len(samples), "native examples and both bracket formats")

    cross_read(exe, before)
    if original:
        cross_read(original, after)
        check_exchange_axes(original, exe, before, after)
        compare_recipes(original, exe, after)
    require((before / "bracket.png").read_bytes() == (after / "bracket.png").read_bytes(),
            "Bracket snapshot bytes differ. Check the rendering backend and compare the images.")
    print("Identical snapshot bytes: True")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cli", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--baseline", type=Path, help="Original CLI capture directory")
    parser.add_argument("--baseline-cli", type=Path, help="Use the original CLI to reopen the new exports too")
    args = parser.parse_args()
    if args.baseline_cli and not args.baseline:
        parser.error("--baseline-cli requires --baseline")
    exe = args.cli.resolve()
    out = args.output.resolve()
    require(not out.exists() or not any(out.iterdir()), "Use an empty capture directory")
    capture(exe, out, bool(args.baseline))
    if args.baseline:
        compare(args.baseline.resolve(), out, exe, args.baseline_cli.resolve() if args.baseline_cli else None)


if __name__ == "__main__":
    main()
