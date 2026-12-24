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

The runner starts with the unchanged design. Each candidate starts from that same file. A narrower bracket can weigh less and still fail its width requirement. Only passing candidates appear in `ranked`, lightest first. Ties retain input order, starting with the baseline. The study returns 0 for a recommendation, 1 if no candidate qualifies and 2 for an invalid study or unusable report. It checks the native file digest before and after the run. Keep external references and material libraries fixed during the comparison.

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

[Agent architecture](architecture/AGENT-ARCHITECTURE.md) · [MCP configuration](mcp.md) · [CLI reference](book/src/guide/cli-reference.md)
