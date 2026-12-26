# Agentic FORMA verification

This source preview adds a way to ask whether a model meets a measurable brief, compare parameter choices and explain a recommendation. The examples run locally. The engineer defines the limits and decides whether to change the design.

[Run the studies](../engineering-studies.md) · [Agent architecture](../architecture/AGENT-ARCHITECTURE.md) · [Integration guide](../mcp.md) · [Earlier baseline](REGRESSION-REPORT.md)

## Where the FORMA name appears

| Surface | Current behaviour |
| --- | --- |
| Studio and web | Guide opens the [workspace guide](../product/USER-EXPERIENCE.md). GitHub opens the FORMA repository. Existing button visibility preferences are retained. |
| Reporting | The standard build opens a public GitHub draft. A compatible private ticket service requires an explicit `FORMA_TICKETS_URL`. See [reporting](../problem-reports.md) before enabling it. |
| Native files | The four [file icons](../../assets/icons/documents/README.md) distinguish parts, assemblies, drawings and templates. The app and CLI use separate executable names. |
| Agent clients | The MCP catalog advertises `forma://` resources, including `forma://review`. The [bundled guides](../../skills/README.md) use the `forma-` prefix. |
| STEP and IGES | Use `forma` for the native reader or writer and `cadmpeg` for the alternative. The reader recognizes the producer and up axis of earlier exports. |
| Client libraries | Python uses `import forma`. TypeScript uses `@hermonai/forma`. Both expose `FormaError`. Rebuild bindings with the same CLI as the server. |

## What the checks cover

The [identity check](../../scripts/check-forma-identity.py) scans the current product pages, architecture, user guide, agent instructions, client READMEs, translations and FORMA vector masters. It permits specific literal file-format tags where users must enter or recognize them. The continuous integration workflow runs it alongside the asset and guide checks.

The [migration guide](REBRANDING-MIGRATION.md) identifies aliases supported for existing users. Source licences, credit records, the original test files, historic issue references, earlier protocol identifiers and independent dependencies retain their names. [Engineering decision sources](DESIGN-HISTORY.md), [earlier demonstrations](HISTORICAL-DEMONSTRATIONS.md) and the [original showcase](HISTORICAL-SHOWCASE.md) remain indexed separately from the product guide. Workshop uses an external signed index. The optional metrics integration is excluded from default builds. See [privacy](../privacy.md) and the [licensing review](LICENSING-AUDIT.md).

## How to repeat the comparison

Build the CLI and use the [two study recipes](../engineering-studies.md). The JSON report includes all attempted alternatives, a digest of the source design and signed margins. The brief compares the complete model in its current orientation. Body dimensions are measured along the world axes. A passing candidate can still have an unsuitable material, insufficient clearance or inadequate strength.

For the original command and geometry comparison, follow [verification setup](../development/TESTING.md). The comparison accounts for the renamed exchange option and URI scheme, then checks command IDs, schema constraints, previous MCP tool contracts, measurements, reference cases and the sample snapshot. Earlier problem cases are recorded in the [initial report](REGRESSION-REPORT.md).

## Measured results on macOS arm64

The command-line build used Rust 1.99.1 and locked dependencies. The comparison used the original capture identified in the [initial report](REGRESSION-REPORT.md). No design was uploaded to a model provider.

| Design and alternative | Key dimension | Mass | Result |
| --- | ---: | ---: | --- |
| Bracket, original | 60.00 mm wide | 28.877 g | Pass |
| Bracket, narrow | 58.00 mm wide | 27.889 g | Width and volume too small |
| Bracket, trim | 59.95 mm wide | 28.852 g | Lightest passing option |
| Bracket, wide | 62.00 mm wide | 29.866 g | Width and volume too large |
| Enclosure, original | 29.0 mm tall | 58.091 g | Pass |
| Enclosure, low profile | 28.5 mm tall | 57.660 g | Lightest passing option |
| Enclosure, deep | 31.0 mm tall | 59.814 g | Height exceeds limit by 1.0 mm |
| Enclosure, thicker walls | 29.0 mm tall | 65.961 g | Mass exceeds budget by 3.961 g |

The bracket trim saves about 0.025 g and halves the available margin to the nearest width limit. That trade may favour keeping the original, even when the study ranks trim first. A 24.5 mm case height produces a 28.5 mm overall enclosure. Confirm the internal clearance before adopting it.

- All 1,220 command IDs matched. The catalog contains 1,178 implemented entries and 42 planned entries. The MCP menus list 12 default tools, 20 with Conjure and 43 in expanded mode. Each includes `check_requirements`. The previously listed tools retained their schemas after accounting for the native exchange selector name.
- The 91 reference cases reproduced the recorded outcomes, including the known `80-fillet-taper-to-fit` failure. The 12 earlier designs matched their reference measurements. Two still have unresolved split-body features. Six native examples reopened, and the sample bracket snapshot was byte-identical to the original.
- The 24 exchange checks covered two producers, STEP and IGES, opening and inserting, and three selector spellings across two readers. Each preserved producer identity and the Z-up axis.
- An impossible brief returned no recommendation. Invalid bounds, duplicate alternatives, a reserved name, an unknown parameter and an oversized candidate set were refused. The rejected bracket retained its JSON evidence with `--allow-errors`, and its input digest did not change.

These results cover the supplied examples and reference cases. They do not qualify the parts for manufacture.

## Integration checks

The Studio sample returned a passing minimum body count and a failing maximum on the same document and revision. Repeated review reads confirmed that neither check edited the design. Separate tests rejected a revision change and a switch between two documents with the same revision number. All six combinations of STEP or IGES with the two current writer choices and the earlier alias reopened with one body and the expected bracket volume.

The [client tests](../development/TESTING.md) exercised real headless sessions. Python passed 57 tests and skipped one test that requires two archive names for a platform. TypeScript passed 13 tests and its type check. The interface kit and plugin authoring suites passed 823 tests. The build tools passed 409 tests. The packaging tests passed 44 cases on this Mac, including checks of Windows installer fixtures. Those fixtures do not exercise an installation on a Windows machine.

The native rerun passed 60 CLI unit tests, 193 CLI integration tests, 315 MCP tests and 240 Studio tests. The CLI suite leaves the reference geometry run to a separate job. The comparison above includes that run. The workspace lint check passed with warnings treated as errors after the host and shared UI agreed on the usage statistics default. These were targeted test suites. The complete workspace test matrix was not replayed.

## Desktop and browser previews

The locally signed macOS app opened the sample plate. Its bundled CLI produced the same study results as the standalone CLI. The targeted interface run passed 162 tests covering links, agent activity names, chat, title bar actions and issue reports.

The WebAssembly preview used the standard development optimization settings. A faster experimental build exceeded the packager's function limit. For local offline use, the preview omits the optional debug name section and carries updated integrity and cache metadata. Chrome opened the sample with nine history entries. Both browser API names measured one body at 34,793.840 mm³. Browser tests also exercised saving and reopening, drawing output, background computation and camera restoration. All 20 offline and update scenarios passed on the packaged preview.

## Component checks and adaptive studies

The [enclosure grid](../engineering-studies.md#6-compare-competing-objectives) evaluated the original enclosure and ten combinations of wall thickness and case height. Six passed. Of those, the following four gave the best trade-offs for lower total mass and greater external case height.

| Choice | Measured case height | Assembly mass | Mass change from baseline |
| --- | ---: | ---: | ---: |
| trial-01 | 24.0 mm | 57.229 g | −0.862 g |
| trial-03 | 24.5 mm | 57.660 g | −0.431 g |
| baseline | 25.0 mm | 58.091 g | 0 |
| trial-05 | 25.5 mm | 58.522 g | +0.431 g |

Trial `trial-07` reached a case height of 26 mm and passed the numeric limits. Its lid bounds reached the reserved harness box, which sent it to review. The screen makes no claim about an exact collision. The model used its default material, so the mass results depend on that assumed density.

The [bracket search](../engineering-studies.md#7-let-measurements-choose-the-next-trial) tested ten widths, including the original 60 mm as one endpoint. The final failing width was 59.8984375 mm. The 59.90625 mm trial passed at 28.831 g with 0.00625 mm remaining to the lower width limit. A lighter candidate gives up width allowance. Both studies kept the source file digests unchanged.

The [study tests](../../python/tests/test_study.py) exercise conflicting objectives, ties, a search budget, unresolved evidence, malformed input, report output and both examples. Chrome opened the reports at desktop and phone widths with no network requests. Selecting a trial updated the evidence. An impossible brief produced no recommendation. The connected macOS preview returned pass, review and fail on one plate without changing its document ID or revision. The CLI bundled in that preview also checked both enclosure bodies.

The focused native rerun passed 60 CLI unit tests, 194 CLI integration tests, 318 MCP tests and 240 Studio tests. The separate geometry oracle was skipped. The Python suite passed 69 tests with one platform-specific skip. All 13 TypeScript tests and the type check passed. Workspace lint passed with warnings treated as errors. The full workspace test build was stopped before the workspace and WebAssembly test stage completed. The 20 offline checks used the existing packaged browser preview.
