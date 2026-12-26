"""Evidence selection and bounded searches in the standalone FORMA study runner."""
import json
from pathlib import Path
import runpy
import subprocess
import sys

import pytest

from forma._mcp import locate_cli


ROOT = Path(__file__).resolve().parents[2]
RUNNER = ROOT / "scripts" / "forma-study.py"
EXAMPLES = ROOT / "examples" / "engineering"
study = runpy.run_path(str(RUNNER))


def test_independent_objectives_keep_ties_and_explain_dominance():
    goals = study["objectives"](
        {"mass_g": {"max": 80}, "bodies": [{"name": "Base", "size_y_mm": {"max": 20}}]},
        [("minimize", "mass_g"), ("maximize-margin", "Base/size_y_mm")],
    )

    def row(mass, headroom, status="pass"):
        return {"values": [mass, headroom], "evidence": {"status": status}}

    rows = {
        "baseline": row(12, 2), "thin": row(11, 1), "tied": row(11, 1),
        "heavy": row(14, 1), "incomplete": row(None, 3, "review"), "rejected": row(9, 4, "fail"),
    }
    result = study["compare"](rows, goals)
    assert result["frontier"] == ["baseline", "thin", "tied"]
    assert result["recommendation"] is None
    assert rows["heavy"]["dominated_by"] == ["baseline", "thin", "tied"]
    assert rows["thin"]["delta_from_baseline"] == [-1, -1]
    assert rows["incomplete"]["delta_from_baseline"] == [None, 1]
    assert "dominated_by" not in rows["rejected"]
    assert goals[1]["field"] == "margin"
    assert study["read_value"]({"status": "pass", "bodies": [{"name": "Base", "checks": [
        {"metric": "size_y_mm", "margin": 2, "observed": 18, "status": "pass"}
    ]}]}, goals[1]) == 2


def test_single_objective_keeps_original_fields_order_and_no_solution():
    goals = study["objectives"]({"mass_g": {"max": 2}}, [("minimize", "mass_g")])
    rows = {k: {"values": [v], "evidence": {"status": "pass"}} for k, v in [("baseline", 2), ("a", 1), ("b", 1)]}
    result = study["compare"](rows, goals)
    assert result["schema"] == "forma.study/1"
    assert result["ranked"] == ["a", "b", "baseline"]
    assert result["recommendation"] == "a"
    assert rows["b"]["observed"] == 1
    for row in rows.values():
        row["evidence"]["status"] = "fail"
    rejected = study["compare"](rows, goals)
    assert rejected["ranked"] == rejected["frontier"] == []
    assert rejected["recommendation"] is None


def test_grid_order_budget_and_malformed_inputs():
    assert study["expand_grid"]({"z": ["2 mm", "3 mm"], "a": ["1 mm"]}) == {
        "trial-01": {"a": "1 mm", "z": "2 mm"}, "trial-02": {"a": "1 mm", "z": "3 mm"}
    }
    for grid in [{}, {"a": []}, {"a": ["1", "1"]}, {"a": ["1", 1]}, {str(i): ["1", "2"] for i in range(6)}]:
        with pytest.raises(ValueError):
            study["expand_grid"](grid)
    for goals in [[], [("minimize", "unknown")], [("minimize", "mass_g"), ("maximize", "mass_g")]]:
        with pytest.raises(ValueError):
            study["objectives"]({"mass_g": {"max": 10}}, goals)


@pytest.mark.parametrize("statuses,reason", [
    (["pass", "pass"], "unbracketed"), (["review", "fail"], "review"),
    (["fail", "pass", "review"], "review"), (["pass", "fail", "pass"], "budget"),
    (["fail", "pass", "mixed"], "review"),
])
def test_bisection_stops_on_inconclusive_measurements_or_budget(statuses, reason):
    plan = study["refinement"]({"parameter": "width", "lower_mm": 0, "upper_mm": 2,
                                 "resolution_mm": 0.1, "max_trials": 3})
    seen = []

    def inspect(params):
        state = statuses[len(seen)]
        seen.append(params["width"])
        return {"evidence": {"status": "fail" if state == "mixed" else state, "checks": [],
                             "blockers": [], "warning_count": 0,
                             "keep_out": [{"status": "review" if state == "mixed" else "pass"}]}}

    search = study["refine"](plan, {}, inspect)
    assert search["stop"] == reason
    assert seen == ["0 mm", "2 mm", "1 mm"][:len(statuses)]


def test_rendering_preserves_text_and_existing_files(tmp_path):
    report = tmp_path / "report.html"
    payload = {"name": "</script><h1>changed</h1>"}
    study["write_review"](report, payload)
    html = report.read_text(encoding="utf-8")
    assert payload["name"] not in html
    assert json.loads(html.split('id="data">', 1)[1].split("</script>", 1)[0]) == payload
    with pytest.raises(FileExistsError):
        study["write_review"](report, {})


def test_search_locates_bracket_transition_without_editing_the_saved_part(tmp_path):
    cli, _ = locate_cli()
    part = tmp_path / "bracket.sc"
    subprocess.run([cli, "run", ROOT / "examples/bracket.json", "--save", part, "--quiet"], check=True)
    before = part.read_bytes()
    run = subprocess.run([sys.executable, RUNNER, part, EXAMPLES / "bracket-limits.json", EXAMPLES / "bracket-search.json",
                          "--refine", "--minimize", "mass_g", "--cli", cli], check=True, capture_output=True, text=True)
    result = json.loads(run.stdout)
    search = result["search"]
    assert search["stop"] == "resolution"
    low, high = search["interval_mm"]
    assert low < 59.9 <= high and high - low <= 0.01
    assert search["endpoint_status"] == ["fail", "pass"]
    best = result["alternatives"][result["recommendation"]]
    assert best["evidence"]["status"] == "pass"
    assert best["values"][0] < result["alternatives"]["baseline"]["values"][0]
    assert part.read_bytes() == before


def test_enclosure_grid_compares_per_body_objectives_and_rejects_harness_overlap(tmp_path):
    cli, _ = locate_cli()
    part = tmp_path / "enclosure.sc"
    subprocess.run([cli, "run", ROOT / "examples/acceptance/sensor_enclosure.json", "--save", part, "--quiet"], check=True)
    review = tmp_path / "review.html"
    run = subprocess.run([sys.executable, RUNNER, part, EXAMPLES / "enclosure-assembly.json", EXAMPLES / "enclosure-grid.json",
                          "--grid", "--minimize", "mass_g", "--maximize", "Case/size_z_mm", "--cli", cli,
                          "--review-html", review], check=True, capture_output=True, text=True)
    result = json.loads(run.stdout)
    trials = result["alternatives"]
    assert len(trials) == 11
    assert result["recommendation"] is None
    assert "baseline" in result["frontier"] and "trial-01" in result["frontier"]
    assert trials["trial-01"]["values"][1] == pytest.approx(24)
    assert trials["trial-01"]["delta_from_baseline"][0] < 0
    assert "baseline" in trials["trial-02"]["dominated_by"]
    assert trials["trial-07"]["evidence"]["status"] == "review"
    assert trials["trial-07"]["evidence"]["keep_out"][0]["overlapping_bounds"] == ["Lid"]
    assert "trial-07" not in result["frontier"]
    assert result["design_sha256"] in review.read_text(encoding="utf-8")
