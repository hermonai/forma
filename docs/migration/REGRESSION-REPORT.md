# FORMA regression report at the initial fork

For the current review tool, runtime names and browser coverage, see the [Agentic FORMA report](AGENTIC-FORMA.md).

Compared the fork at `8e6f263d7b086595e72bc1db0c9b8f4efe366680` and FORMA on macOS arm64, using Rust 1.99.1, locked dependencies and local development builds. Both command-line programs operated on the same example inputs. No hosted model, uploaded design, store submission or published release was required.

**Result.** The measured native and exchange outputs agree on the tested workflows. Both executables reproduced one numerical failure, two rejected regression recipes and rebuild errors in two legacy designs. No claim of exhaustive parity is made. [Command and subsystem matrix](UPSTREAM-CAPABILITY-PARITY.md) · [Repeat the comparison](../development/TESTING.md)

## Measured bracket

The same [recipe](../../examples/bracket.json) was saved to native and STEP files. Each was reopened by its producer. Each program then opened the other’s native and STEP files. Both also read the six native example saves produced by the other program.

| Quantity | Original native | FORMA native | Original STEP | FORMA STEP |
| --- | ---: | ---: | ---: | ---: |
| Volume (mm³) | 22385.309770 | 22385.309770 | 22385.309770 | 22385.309770 |
| Surface area (mm²) | 9215.309709 | 9215.309709 | 9215.309709 | 9215.309709 |
| Mass with sample density (g) | 28.877050 | 28.877050 | 28.877050 | 28.877050 |
| Faces / edges / vertices | 11 / 27 / 18 | 11 / 27 / 18 | 11 / 27 / 18 | 11 / 27 / 18 |

The CLI snapshot files were byte-identical. STEP was compared by read-back properties, since header metadata can differ. The comparison omits execution times and checks numerical reports at full returned precision.

## Workflows

| Check | Observed outcome |
| --- | --- |
| Commands | 1,220 matching IDs and input/output contracts, including the same 42 planned markers. Descriptions, display titles, examples and schema comments were excluded. |
| Geometry reference suite | Both builds passed 90 of 91 cases. All 753 individual check records agreed, including expected values and measured values. |
| STEP and IGES identification | Both readers reported the correct producer and Z-up axis for both applications’ exports, using both open and insert. All 16 combinations passed in FORMA. All eight equivalent reads of original exports passed in the original application. |
| Existing native documents | All 12 opened. Ten clean rebuilds. The same two split-body files retained five unresolved references. [Details](BACKWARD-COMPATIBILITY.md). |
| Book and regression recipes | 56 of 58 pairs ran, saved and reopened cleanly, with matching numerical reports. The other two returned identical errors. |
| Additional examples | Five acceptance projects and the Chebyshev mechanism ran, saved and reopened. Numeric reports agreed, with no feature errors. |
| MCP | All 11 default, 19 Conjure and 42 expanded tool contracts matched. The default surface retained 5 prompts, 3 existing resources and 5 templates. The comparison includes tool annotations. Existing design reads worked. The additional review resource returned consistent revisions on two successive reads in headless mode and in a live Studio sample. |
| Command-line tests | 60 CLI unit tests and 192 integration tests passed in each build, including native plugin execution, importer and exporter packages, invalid manifests and permission limits. One test was ignored in each integration run. A repeat run first reused a stored STEP conversion, skipping the reader spans under test. The profiling test now uses a fresh local import store and passed on repeat. |
| Selected Rust suites | FORMA passed 6,504 tests with 70 ignored over two runs. This includes the 252 CLI tests above, 2,926 document, 470 geometry, 1,484 file I/O, 312 MCP, 934 sketch and 126 viewport tests. The panel layout library had no unit tests. The separate build-tool tests appear below. This was not the entire workspace suite. |
| Stable identifiers | All 16 focused tests for legacy object conversion, mesh face identity and sheet-rule packs passed after restoring the original identifiers. |
| Modelling guidance | The unmodified expectations had the same 9 failures and 63 passes on both executables. Corrected the guide and tests for slot construction geometry, analytic volumes, shell order, standoff rebuilds and optional warnings. The revised 75 checks passed on both executables. |
| Desktop | Original and FORMA native apps opened the sample with Metal and answered authenticated UI inspection, document revision and screenshot requests. The bundled launcher also inspected the original native save. Both a second launch with the same profile and an isolated copy of a profile created by the original sample restored the panels. An interim FORMA profile with unshipped panel IDs triggered a layout reset notice. |
| Browser | WebAssembly and Trunk development builds succeeded. Chrome loaded the [sample](../screenshots/web-sample.png) with WebGPU and accepted menu input. Both browser API names returned the same body volume of 34793.840373 mm³ and nine timeline features. Browser checks passed command discovery, undo and redo, save and import, DXF export, Form worker operations, M2 plate drawing persistence and camera restoration. The web backend logs an unsupported native window-title command. A development build without the optional deployment manifest produced two local build.json misses. Generating the manifest with the offline packaging tool removed both. |
| Offline web | All 20 scenarios passed with the small test fixture and again with an actual local WebAssembly build after stripping the optional function-name section. These covered cached starts, interrupted updates, multiple tabs, independent paths, sign-in redirects and retiring old copies. The local preview also passed the browser API suite. A separate offline reload of that preview in a fresh Chrome profile created and measured a 10 × 20 × 30 mm box at 6,000 mm³. |
| Python | Generated 1,178 commands and 11 tools. 56 tests passed, 1 skipped. A platform-independent wheel installed in a clean environment. Both import names resolved to the same Session type. |
| TypeScript | Frozen dependency install, type checking and 12 Bun tests passed with 105 assertions. |
| Packaging | 44 packaging tests passed, including AppImage behaviour and Windows icon checks under PowerShell. The local macOS bundle with both Quick Look extensions passed ad-hoc signature verification. No OS installation, Developer ID signing, notarization or store submission. |
| Resources | 632 SVG masters passed the icon checks. All 671 IDs had artwork, with 1,047 command assignments and 20 passing tooling tests. All 1,503 files detected after book generation had attribution entries. |
| Documentation and static checks | Feature list and mdBook generated. All 409 xtask tests and 94 repository automation checks passed. Formatting, Clippy on the application targets, ShellCheck on packaging scripts and actionlint on the workflows passed. Workspace layers, catalogues, agent instructions and packaging script syntax were checked. |

## Open issues

- Case `80-fillet-taper-to-fit` reports 2412.492231 mm² against a reference of 2415.154393 mm² on both programs. The original tolerance and reference are unchanged.
- Both programs refused [the cut-to-face example](../../examples/regressions/cut_up_to_face_leaves_skin.json) because an extrusion lost its face reference. Both refused [the shell example](../../examples/regressions/fuzz_seed_158_shell.json) at step 8 because the offset could not be certified. Neither failure was counted as a successful replay.
- Reopening is not sufficient for the two legacy designs with missing references. Check their timeline before saving or exporting.
- The full offline update suite timed out on the first cache fill with the unstripped 532 MiB development module. A larger browser cache allowed one full-size offline reload but failed on repeat. Removing only WebAssembly debug names from a local copy brought it to 393 MiB. The copy used a regenerated integrity value and offline manifest. A normal Trunk debug build retires any offline worker. Validate the optimized production package and browser cache limits before distributing an offline build.
- The matrix gives 75 commands direct workflow credit and records 1,145 at schema level only, including 42 placeholders. The test set does not cover every command, third-party plugin, OS, printer, locale, graphics driver, installed update path, offline channel or cloud service. The replacement artwork has no inherited visual approval. See the [release checklist](../development/RELEASE.md).
- Neither model validity, a mass calculation nor an unchanged revision establishes structural safety, tolerance compliance or manufacturability.
