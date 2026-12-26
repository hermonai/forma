# Compare design alternatives in FORMA

A mounting bracket needs to fit a space, stay close to a nominal width and meet a mass budget. An agent may suggest a narrower part. The engineer decides whether that suggestion is worth testing and what limits matter.

This example checks a solid model in millimetres. The mass calculation uses the density in the model. The limits are illustrative. They say nothing about fastener loads, fatigue, tolerances on individual holes or the strength of the material.

## 1. Keep the requirements separate from the design

Use a current [CLI build](building.md) on your PATH and work from the repository root. Use a new working directory for the generated design.

```sh
mkdir -p target/study
forma run examples/bracket.json --save target/study/bracket.sc
forma inspect target/study/bracket.sc --requirements examples/engineering/bracket-limits.json
```

The [brief](../examples/engineering/bracket-limits.json) uses inclusive minimum and maximum values. Missing units in measurement names, unknown keys, empty ranges, negative values and reversed limits are rejected. For a nominal dimension, specify an acceptable interval. Exact equality can make a comparison sensitive to rounding.

| Metric | What FORMA checks |
| --- | --- |
| `body_count` | Number of measured bodies, including placements. Limits must be whole numbers. |
| `size_x_mm`, `size_y_mm`, `size_z_mm` | Overall span from the smallest lower bound to the greatest upper bound along a world axis. Orientation matters. |
| `volume_mm3` | Sum of volumes for closed bodies. Overlapping bodies count separately. |
| `area_mm2` | Sum of measured surface areas. Internal contact surfaces remain in the sum. |
| `mass_g` | Sum of measured masses for closed bodies. Verify the assigned material and density. |

Each row in `requirements.checks` gives the observed value, limits, status and signed margin in that metric's units. The nearest limit determines the margin. A negative margin is the shortfall. A zero margin meets the limit.

- **pass** means every requested limit was met and the checked reports were clear.
- **fail** means at least one measured value is outside its limits.
- **review** means the evidence needs attention. Check missing properties, warnings, a failed feature or an incomplete body list. Unknown measurements have a null margin.

Both fail and review give a nonzero CLI exit status, including with `--allow-errors`. Use `--json-out report.json` to preserve the result. With a recipe as input, the CLI executes that recipe. Only use trusted recipes. Use a saved design for a study.

## 2. Compare independent trials

The [study runner](../scripts/forma-study.py) uses Python 3.11 or newer and the standard library. Supply one to 32 [named candidates](../examples/engineering/bracket-variants.json) with up to 16 parameter expressions each. The objective must be one of the checked metrics.

```sh
python3 scripts/forma-study.py target/study/bracket.sc \
  examples/engineering/bracket-limits.json examples/engineering/bracket-variants.json \
  --minimize mass_g > target/study/results.json
```

The runner starts with the unchanged design. Each candidate starts from that same file. A narrower bracket can weigh less and still fail its width requirement. Only passing candidates appear in `ranked`, lightest first. Ties retain input order, starting with the baseline. This single-objective study returns 0 for a recommendation, 1 if no candidate qualifies and 2 for an invalid study or unusable report. It checks the native file digest before and after the run. Keep external references and material libraries fixed during the comparison.

### A second study with two bodies

Build the [sensor enclosure](../examples/acceptance/sensor_enclosure.json) and compare the lid and case together. The overall Z dimension is the distance from the bottom of the case to the top of the lid. Adding the two body heights would count their overlap twice.

```sh
forma run examples/acceptance/sensor_enclosure.json --save target/study/enclosure.sc
python3 scripts/forma-study.py target/study/enclosure.sc \
  examples/engineering/enclosure-limits.json examples/engineering/enclosure-variants.json \
  --minimize mass_g > target/study/enclosure-results.json
```

The alternatives change case height or wall thickness. The brief checks the number of bodies, overall dimensions and mass. Board clearance, connector access and the mechanical fit of the lid require separate checks.

## 3. Interpret the ranking

In the [measured examples](migration/AGENTIC-FORMA.md#measured-results-on-macos-arm64), reducing the bracket width by 0.05 mm saves about 0.025 g. It also cuts the margin to the nearest width limit from 0.10 to 0.05 mm. If the manufacturing process needs that extra allowance, keep the nominal width or tighten the brief before running the next study.

The low-profile enclosure saves about 0.431 g. The case height is the input and the assembled height is the measured output. Use the latter to decide whether the enclosure fits.

## 4. Review the evidence with an agent

Start `forma mcp --headless --in target/study/bracket.sc` from a compatible client, or connect to an open Studio document. Call `check_requirements` with the brief under `requirements`. For example, the following request checks width and mass.

```json
{"jsonrpc":"2.0","id":12,"method":"tools/call","params":{"name":"check_requirements","arguments":{"requirements":{"size_y_mm":{"min":59.9,"max":60.1},"mass_g":{"max":30}}}}}
```

A useful instruction for an agent is “Read the active design and check the brief. Compare the width alternatives without saving. Tell me which candidates failed, show their margins and name the assumptions about material. Wait for approval before changing the open part.”

The tool returns a document ID and revision. If either changes during a check, the tool refuses the result. Compare that pair with `forma://review` before applying an approved change. Run the same checks again, then reopen the saved copy. A scenario can satisfy the brief and still need specialist analysis.

## 5. Check the case and lid separately

The [assembly brief](../examples/engineering/enclosure-assembly.json) caps the whole enclosure at 62 g and the lid at 26 g. A light case cannot compensate for an overweight lid. The same brief reserves a space for a harness.

```sh
forma inspect target/study/enclosure.sc --requirements examples/engineering/enclosure-assembly.json
```

Read the full `bodies` array in the inspection first. In MCP, call `measure` without summarizing it. Use the exact world body name from that result, including any occurrence suffix. Select a specific placement, even when several placements share a definition. Names can change after edits. Verify the intended placement again on the new revision.

| Field in the brief | Interpretation |
| --- | --- |
| `bodies` | One to 32 uniquely named entries. Give each at least one numeric limit or a material name. Missing or ambiguous names require review. The report includes the number of matches. |
| Body dimensions, `area_mm2`, `volume_mm3`, `mass_g` | Same units as the whole model, evaluated on this placement alone. A body excluded from the model mass contributes 0 g. Check mass inclusion before interpreting results. |
| `density_g_cm3` | A body-only range in g/cm³. An open body lacks this measurement and needs review. |
| `material` | An exact, case-sensitive name. A mismatch fails. An unknown name in the measurement needs review. The example explicitly checks the model's placeholder `Default` at 1.29 g/cm³ to detect changes. Specify a real engineering material and its own density range for production work. |
| `keep_out` | One to 16 uniquely named boxes in world coordinates. Each has `min_mm` and `max_mm`, each an XYZ triple with a positive span on every axis. Every placement is checked. |

`requirements.bodies` contains per-body numeric checks, margins and any material comparison. `requirements.keep_out` records the number of overlapping bounds, up to eight names and the number of missing bounds. A clear result requires separation from every measured bounding box. Touching or overlapping bounds need review. For example, a cable routed through a hollow case could be clear even when its box overlaps the case bounds. Use an interference or distance analysis to investigate. A failed limit can coexist with unresolved checks. Read all rows.

## 6. Compare competing objectives

The following experiment uses the [grid](../examples/engineering/enclosure-grid.json) to try five heights at two wall thicknesses. It seeks lower assembly mass and a taller case. Case height is a measured external span. Check usable board clearance separately.

```sh
python3 scripts/forma-study.py target/study/enclosure.sc \
  examples/engineering/enclosure-assembly.json examples/engineering/enclosure-grid.json \
  --grid --minimize mass_g --maximize Case/size_z_mm \
  --review-html target/study/enclosure.html > target/study/trade.json
```

Open `target/study/enclosure.html` in a browser. Select any point or table row to see its proposed expressions, changes from baseline and the evidence behind the decision. The chart shows the first two objectives and the table shows all of them. The file works offline and contains the study data. Use a fresh filename each time. No report control changes the model.

- `--grid` takes one to 16 parameter names with distinct expression strings for each. The product must fit 32 trials. Names are sorted before enumeration and the last name varies fastest.
- Supply one to six objectives in priority-neutral order. Use `--minimize` or `--maximize` for a checked measurement. Use `--maximize-margin` for distance to the nearest specified limit. Prefix a body metric with its name and a slash, quoting the selector if needed.
- Each `values` array follows the objective order. Each `delta_from_baseline` is trial minus baseline in the original units. An unavailable difference is null.
- Only passing trials compete. A design dominates another when it does at least as well on all objectives and better on one. `dominated_by` names those alternatives. The Pareto `frontier` contains every passing design with no such alternative, including ties.

A single objective gives a ranking. With several objectives, a unique frontier member gets the recommendation. Several frontier members leave it null. The study exits 0 when there is a passing choice, 1 when there is none and 2 when the comparison could not be completed. The original single whole-model `--minimize` form retains `forma.study/1`. New objectives and adaptive searches use `forma.trade-study/1`.

In this example, six of eleven designs pass. Four remain on the frontier, including the unchanged model. The 24 mm case with a 2 mm wall saves about 0.862 g and loses 1 mm of height. At 26 mm with the same wall, the lid bounds reach the harness box and trigger review. These observations concern only the combinations tested.

## 7. Let measurements choose the next trial

A bracket narrower than 59.9 mm fails the fit requirement. An agent can use the [bounded search](../examples/engineering/bracket-search.json) to find a measured passing width near that threshold.

```sh
python3 scripts/forma-study.py target/study/bracket.sc \
  examples/engineering/bracket-limits.json examples/engineering/bracket-search.json \
  --refine --minimize mass_g --maximize-margin size_y_mm \
  --review-html target/study/bracket.html > target/study/search.json
```

Use a millimetre-valued parameter and an interval where you expect one transition. The runner rebuilds both endpoints. If one passes and the other fails, it tests the midpoint and replaces the endpoint with the same outcome. Each measurement comes from a fresh trial. The objective list compares the tested designs independently of the search.

`search` records trial order, the final interval, both endpoint outcomes and the stop reason. `resolution` means the interval reached the requested width. `budget` means the two to 32 permitted trials ran out. `precision` means no distinct midpoint could be tested. `unbracketed` means the endpoints had the same outcome. `review` stops refinement on unresolved evidence, even if another requirement failed. A passing choice can remain available after an early stop. Check the stop reason before drawing conclusions about the boundary.

The example reaches 59.8984375 mm (fail) and 59.90625 mm (pass) after ten trials. The lighter passing endpoint has only 0.00625 mm of width allowance. Compare that with the original 0.10 mm before approving a change. Disjoint feasible ranges, other transitions or better designs outside the samples can be missed. A numerical search resolution says nothing about process capability.

[Agent architecture](architecture/AGENT-ARCHITECTURE.md) · [MCP configuration](mcp.md) · [CLI reference](book/src/guide/cli-reference.md)
