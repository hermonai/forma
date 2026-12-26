# FORMA Agent

FORMA Agent uses the existing [in-app chat](../agent-chat.md) and [MCP server](../mcp.md). A configured model or human supplies the plan. The engine executes the commands, and the reviewer decides whether the result meets the design intent. No bundled model or cloud account is required for the deterministic tools.

## Agentic FORMA

An agent proposes changes against an explicit set of requirements. A deterministic evaluator compares the model with those limits. The same evaluator serves the CLI and MCP. The optional study runner starts one CLI session per alternative, checks the input digest and compares passing candidates without saving edits.

| Evidence | Producer | Decision |
| --- | --- | --- |
| `forma.review/1` | `forma://review` | Identify the model and revision to discuss. |
| `forma.requirements/1` | `check_requirements` or `forma inspect --requirements` | Report measured values, signed margins and missing evidence. |
| `forma.study/1` | [Study runner](../../scripts/forma-study.py) | Rank eligible alternatives against a single objective. |
| `forma.trade-study/1` | [Study runner](../../scripts/forma-study.py) and [offline report](../../scripts/forma-study.html) | Record objectives, trial order, baseline deltas, dominance and the Pareto frontier. |

The MCP tool reads the revision, measures all bodies, inspects the timeline and parameters, then reads the revision again. A changed revision invalidates the read. The tool never sends a command to edit or save the model. A file study has a different identity boundary. Its digest covers the input design alone. Freeze the versions of linked designs, materials and the CLI before relying on comparisons.

[Run a bracket study](../engineering-studies.md) · [Evaluator](../../crates/mcp/src/requirements.rs)

## How the agent chooses a trial

1. The operator supplies limits and the search bounds. The agent reads measured body names and uses an exact match per world placement. Missing, repeated or incomplete evidence blocks acceptance. A material mismatch fails even if the mass is acceptable.
2. The evaluator compares existing world bounding boxes through the geometry library. Touching or overlapping keep-out bounds need closer inspection. A positive finding here identifies a possible conflict.
3. A file study accepts named alternatives, a bounded Cartesian product or a one-parameter search. Refinement bisects a measured pass/fail interval. Warnings, missing measurements or a possible keep-out conflict stop that search. A failing measurement remains visible even when another check needs review.
4. The runner compares passing measurements in their own units. An alternative stays on the frontier if no passing alternative improves an objective without sacrificing another. The report includes actual expressions and evidence for rejected trials too.
5. A report can be opened offline. The HTML template embeds the data as escaped JSON and renders labels as text. It has no command or file-writing interface. Multiple frontier choices need a human priority decision.

## Review a change

1. Write the intended change and acceptance criteria, including units and tolerances. Identify the features that must stay fixed.
2. Read `forma://review` through MCP. Record the document ID, revision, inspection, selection and intended output file. Keep a copy of the starting design.
3. Resolve each proposed command through `find_commands`. Review its input schema and present the parameter changes before authorizing writes. Use the client's approval controls and restrict access to the working directory.
4. Execute the approved operation. Retain its arguments, tool response, execution identity and any warnings. Reinspect after each potentially destructive edit.
5. Read the resource again. Compare measurements, feature errors and references. Open any exported artifact before sign-off. If a requirement remains untested, name it explicitly.

## Evidence contract

Send this JSON-RPC request after MCP initialization.

```json
{"jsonrpc":"2.0","id":7,"method":"resources/read","params":{"uri":"forma://review"}}
```

Decode `result.contents[0].text` as JSON. Schema `forma.review/1` records the producer version, document ID, revision, inspection operation and parameters, measured result, observed selection and validation scope. The server reads `document.revision` before and after `document.inspect` and `document.selection`. It rejects a changed document or revision. Retry against the new state and reconsider the plan.

This check detects a change during collection. Selection can move independently. The record does not authenticate the operator, lock future edits, persist a full audit log or certify physical performance. Keep explicit approval for changes and external delivery.
