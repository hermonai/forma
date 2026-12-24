# Upstream capability parity

This inventory describes the original comparison. [Subsequent interface changes and engineering checks](AGENTIC-FORMA.md) include new advertised resource names, guide names and exchange options.

The comparison uses SolidCraft commit `8e6f263d7b086595e72bc1db0c9b8f4efe366680` and the FORMA 0.69.0 development build on Apple silicon. [Method and measured results](REGRESSION-REPORT.md) · [Reproduce](../development/TESTING.md) · [Original inventory](INITIAL-REPOSITORY-ASSESSMENT.md)

The live registry contains **1,220 commands**. All 1,004 IDs in the original feature guide were present. The remaining 216 are listed separately below. The registry's 42 planned markers take precedence over the older guide's 45 occurrences. Comparing both builds found no missing ID or changed input/output contract after excluding descriptive prose. The generated Python client covers 1,178 non-planned commands.

## How to read the tables

- **PRESERVED** means the named operation ran successfully in the indicated comparable workflow. That result covers only the demonstrated path and parameters. It cannot establish all edge cases.
- **RENAMED** identifies a changed package or launcher. A name mapping does not establish behavioural parity.
- **ENHANCED** denotes a separately tested addition. **INTEGRATED** identifies the new host or client path. **REGRESSION** is reserved for a demonstrated loss relative to the baseline.
- **NOT VERIFIED** includes registration-only comparisons, untested variants and planned placeholders. It is not a claim that an operation failed.

The command ID is the original and current API for scripts, the control protocol and MCP. Replace the launcher `solidcraft-cli` with `forma` in new scripts. For a row's exact parameter and output schema use `forma commands --schemas` and match the ID. An unchanged source path is marked “same path”. Paths are relative to the relevant checkout. Implementation paths prioritize direct command registrations and handler bindings. Where no literal registration was found, the table lists a production reference. Test paths identify a literal command reference in tests or examples. Generated registrations may only have an area-level location. A reference by itself is never a test result.

## Product-level evidence

| ID | Baseline surface | FORMA location or interface | Status | Verification and limits |
| --- | --- | --- | --- | --- |
| CAD-01 | Sketch, constraints, parameters and history | `crates/sketch`, `crates/engine` | PRESERVED | Bracket and enclosure recreated and reopened. Constraint and dimensional inputs are in their JSON recipes. |
| CAD-02 | Solids, fillets and topology | `crates/kernel`, `solidcore` | PRESERVED | Same 753 geometry checks across 91 cases. Tapered fillet case 80 still fails. |
| CAD-03 | Assemblies, joints, movement and traces | `examples/chebyshev-motion-trace.json` | PRESERVED | Motion example ran and reopened. Interactive animation and all joint types remain unverified. |
| CAD-04 | Drawings and dimensions | `examples/acceptance/drawing_m2.json` | PRESERVED | Drawing project ran and reopened. Print fidelity remains unverified. |
| CAD-05 | Forms, midsurface and plastic design | `examples/acceptance` | PRESERVED | Subdivision, two midsurface projects and sensor enclosure reopened without timeline errors. |
| CAD-06 | Sheet metal, welds, fabrication, CAM, simulation | `crates/engine`, `crates/engine-cam` | NOT VERIFIED | Coverage of individual commands below. No full machine, fabrication or simulation qualification. |
| IO-01 | Native and legacy documents | `crates/io`, `crates/doc` | PRESERVED | Twelve legacy documents and a cross-version save opened. Two documents retain five existing broken references. |
| IO-02 | STEP round trip | `crates/exchange`, `crates/io` | PRESERVED | Measured STEP bracket and topology match. Both readers retained STEP and IGES orientation hints across both producers. Drawings, tolerances and vendor-specific variants need further checks. |
| VIS-01 | CLI snapshot | `crates/viewport` | PRESERVED | Matching bracket PNG bytes. Photoreal rendering, GPU variants and material libraries need separate coverage. |
| UI-01 | Native window | `apps/forma-studio` | RENAMED | Sample, native Metal viewport, inspection, revision read and screenshot exercised. Other hosts and long sessions unverified. |
| UI-02 | Browser | `apps/forma-web` | RENAMED | WebGPU sample and browser API tested. Offline update checks passed on a copy without debug symbols. Public channels, persistence migrations and other backends need testing. |
| UI-03 | Localization, keyboard, pen, accessibility, custom themes | `assets/locales`, `crates/ui-egui`, `crates/theme` | NOT VERIFIED | Resource and catalogue checks only. Human review remains open. |
| EXT-01 | CLI | `apps/forma-cli` | RENAMED | Shared dispatcher, commands, run, eval, oracle, snapshot and MCP. OS package launchers require target-host testing. |
| EXT-02 | MCP tools, prompts and resources | `crates/mcp` | PRESERVED | 11 default, 19 Conjure and 42 expanded tool contracts matched. Five prompts, three original resources and five templates retained. Discovery and read paths tested. |
| EXT-03 | Agent inspection | `forma://review` | ENHANCED | Paired reads agreed on document identity and revision in both a headless session and a live Studio sample. This is an observation, not an engineering safety certificate. |
| EXT-04 | Client libraries | `python/src/forma`, `typescript` | INTEGRATED | See automated client results. Existing package registry installations were not modified. |
| EXT-05 | Plugins, scripts and manifests | `crates/craft-plugin`, `crates/script` | NOT VERIFIED | CLI integration tests ran representative guest packages and exercised grants, imports and exports on both hosts. Third-party binaries, UI plugins and external services are unverified. |
| OPS-01 | Packaging, updates, Quick Look and stores | `packaging`, `apps/forma-quicklook` | NOT VERIFIED | Native extensions built. Signed installers, updates, stores and uninstall behaviour not exercised. |
| OPS-02 | Workshop, tickets, telemetry and cloud integrations | `crates/ui-egui` | NOT VERIFIED | No credentials or user designs sent. Check provider ownership and consent before enabling distribution. |

## Workspace map

Each row maps a package manifest. Check the command and product tables for behavioural evidence. Independent kernel and vendor trees retain their own names and histories.

| Original package | Baseline manifest | Current package | Current manifest | Status |
| --- | --- | --- | --- | --- |
| `craft-plugin` | `crates/craft-plugin/Cargo.toml` | `craft-plugin` | same path | NOT VERIFIED |
| `craft-plugin-wasm` | `crates/craft-plugin-wasm/Cargo.toml` | `craft-plugin-wasm` | same path | NOT VERIFIED |
| `craft-script` | `crates/script/Cargo.toml` | `craft-script` | same path | NOT VERIFIED |
| `solidcraft` | `apps/solidcraft/Cargo.toml` | `forma-studio` | `apps/forma-studio/Cargo.toml` | RENAMED |
| `solidcraft-3dx-client` | `crates/threedx-client/Cargo.toml` | `forma-3dx-client` | same path | RENAMED |
| `solidcraft-bookmarks` | `crates/bookmarks/Cargo.toml` | `forma-bookmarks` | same path | RENAMED |
| `solidcraft-cadmpeg` | `crates/cadmpeg/Cargo.toml` | `forma-cadmpeg` | same path | RENAMED |
| `solidcraft-cli` | `apps/solidcraft-cli/Cargo.toml` | `forma-cli` | `apps/forma-cli/Cargo.toml` | RENAMED |
| `solidcraft-color` | `crates/color/Cargo.toml` | `forma-color` | same path | RENAMED |
| `solidcraft-control` | `crates/control/Cargo.toml` | `forma-control` | same path | RENAMED |
| `solidcraft-control-egui` | `crates/control-egui/Cargo.toml` | `forma-control-egui` | same path | RENAMED |
| `solidcraft-derive` | `crates/derive/Cargo.toml` | `forma-derive` | same path | RENAMED |
| `solidcraft-design-preview` | `crates/design-preview/Cargo.toml` | `forma-design-preview` | same path | RENAMED |
| `solidcraft-display-units` | `crates/display-units/Cargo.toml` | `forma-display-units` | same path | RENAMED |
| `solidcraft-doc` | `crates/doc/Cargo.toml` | `forma-doc` | same path | RENAMED |
| `solidcraft-dynamics` | `crates/dynamics/Cargo.toml` | `forma-dynamics` | same path | RENAMED |
| `solidcraft-engine` | `crates/engine/Cargo.toml` | `forma-engine` | same path | RENAMED |
| `solidcraft-engine-app` | `crates/engine-app/Cargo.toml` | `forma-engine-app` | same path | RENAMED |
| `solidcraft-engine-cam` | `crates/engine-cam/Cargo.toml` | `forma-engine-cam` | same path | RENAMED |
| `solidcraft-exchange` | `crates/exchange/Cargo.toml` | `forma-exchange` | same path | RENAMED |
| `solidcraft-feature-cam` | `crates/feature-cam/Cargo.toml` | `forma-feature-cam` | same path | RENAMED |
| `solidcraft-feature-cell-grid` | `crates/feature-cell-grid/Cargo.toml` | `forma-feature-cell-grid` | same path | RENAMED |
| `solidcraft-feature-contact` | `crates/feature-contact/Cargo.toml` | `forma-feature-contact` | same path | RENAMED |
| `solidcraft-feature-drawing` | `crates/feature-drawing/Cargo.toml` | `forma-feature-drawing` | same path | RENAMED |
| `solidcraft-feature-fabrication` | `crates/feature-fabrication/Cargo.toml` | `forma-feature-fabrication` | same path | RENAMED |
| `solidcraft-feature-forms` | `crates/feature-forms/Cargo.toml` | `forma-feature-forms` | same path | RENAMED |
| `solidcraft-feature-frames` | `crates/feature-frames/Cargo.toml` | `forma-feature-frames` | same path | RENAMED |
| `solidcraft-feature-holes` | `crates/feature-holes/Cargo.toml` | `forma-feature-holes` | same path | RENAMED |
| `solidcraft-feature-mesh-fit` | `crates/feature-mesh-fit/Cargo.toml` | `forma-feature-mesh-fit` | same path | RENAMED |
| `solidcraft-feature-plastic` | `crates/feature-plastic/Cargo.toml` | `forma-feature-plastic` | same path | RENAMED |
| `solidcraft-feature-route` | `crates/feature-route/Cargo.toml` | `forma-feature-route` | same path | RENAMED |
| `solidcraft-feature-shaft-spline` | `crates/feature-shaft-spline/Cargo.toml` | `forma-feature-shaft-spline` | same path | RENAMED |
| `solidcraft-feature-sheet-metal` | `crates/feature-sheet-metal/Cargo.toml` | `forma-feature-sheet-metal` | same path | RENAMED |
| `solidcraft-feature-weld` | `crates/feature-weld/Cargo.toml` | `forma-feature-weld` | same path | RENAMED |
| `solidcraft-format` | `crates/format/Cargo.toml` | `forma-format` | same path | RENAMED |
| `solidcraft-geom` | `crates/geom/Cargo.toml` | `forma-geom` | same path | RENAMED |
| `solidcraft-gpu` | `crates/gpu/Cargo.toml` | `forma-gpu` | same path | RENAMED |
| `solidcraft-icon-svg` | `crates/icon-svg/Cargo.toml` | `forma-icon-svg` | same path | RENAMED |
| `solidcraft-image-orientation` | `crates/image-orientation/Cargo.toml` | `forma-image-orientation` | same path | RENAMED |
| `solidcraft-io` | `crates/io/Cargo.toml` | `forma-io` | same path | RENAMED |
| `solidcraft-kernel` | `crates/kernel/Cargo.toml` | `forma-kernel` | same path | RENAMED |
| `solidcraft-kernel-api` | `crates/kernel-api/Cargo.toml` | `forma-kernel-api` | same path | RENAMED |
| `solidcraft-kernel-probe` | `crates/kernel-probe/Cargo.toml` | `forma-kernel-probe` | same path | RENAMED |
| `solidcraft-kernel-services` | `crates/kernel/services/Cargo.toml` | `forma-kernel-services` | same path | RENAMED |
| `solidcraft-kernel-solidcore` | `crates/kernel-solidcore/Cargo.toml` | `forma-kernel-solidcore` | same path | RENAMED |
| `solidcraft-look` | `crates/look/Cargo.toml` | `forma-look` | same path | RENAMED |
| `solidcraft-math` | `crates/math/Cargo.toml` | `forma-math` | same path | RENAMED |
| `solidcraft-mcp` | `crates/mcp/Cargo.toml` | `forma-mcp` | same path | RENAMED |
| `solidcraft-mcp-server` | `crates/mcp-server/Cargo.toml` | `forma-mcp-server` | same path | RENAMED |
| `solidcraft-panel-layout` | `crates/panel-layout/Cargo.toml` | `forma-panel-layout` | same path | RENAMED |
| `solidcraft-profile` | `crates/profile/Cargo.toml` | `forma-profile` | same path | RENAMED |
| `solidcraft-quicklook` | `apps/solidcraft-quicklook/Cargo.toml` | `forma-quicklook` | `apps/forma-quicklook/Cargo.toml` | RENAMED |
| `solidcraft-render` | `crates/render/Cargo.toml` | `forma-render` | same path | RENAMED |
| `solidcraft-sketch` | `crates/sketch/Cargo.toml` | `forma-sketch` | same path | RENAMED |
| `solidcraft-smlib` | `crates/smlib/Cargo.toml` | `forma-smlib` | same path | RENAMED |
| `solidcraft-space-mouse` | `crates/space-mouse/Cargo.toml` | `forma-space-mouse` | same path | RENAMED |
| `solidcraft-testkit` | `crates/testkit/Cargo.toml` | `forma-testkit` | same path | RENAMED |
| `solidcraft-theme` | `crates/theme/Cargo.toml` | `forma-theme` | same path | RENAMED |
| `solidcraft-ui-egui` | `crates/ui-egui/Cargo.toml` | `forma-ui-egui` | same path | RENAMED |
| `solidcraft-ui-intent` | `crates/ui-intent/Cargo.toml` | `forma-ui-intent` | same path | RENAMED |
| `solidcraft-ui-kit` | `crates/ui-kit/Cargo.toml` | `forma-ui-kit` | same path | RENAMED |
| `solidcraft-ui-registry` | `crates/ui-registry/Cargo.toml` | `forma-ui-registry` | same path | RENAMED |
| `solidcraft-ui-text` | `crates/ui-text/Cargo.toml` | `forma-ui-text` | same path | RENAMED |
| `solidcraft-ui-text-macros` | `crates/ui-text-macros/Cargo.toml` | `forma-ui-text-macros` | same path | RENAMED |
| `solidcraft-viewport` | `crates/viewport/Cargo.toml` | `forma-viewport` | same path | RENAMED |
| `solidcraft-viewport-egui` | `crates/viewport-egui/Cargo.toml` | `forma-viewport-egui` | same path | RENAMED |
| `solidcraft-viewport-gpu` | `crates/viewport-gpu/Cargo.toml` | `forma-viewport-gpu` | same path | RENAMED |
| `solidcraft-views` | `crates/views/Cargo.toml` | `forma-views` | same path | RENAMED |
| `solidcraft-web` | `apps/solidcraft-web/Cargo.toml` | `forma-web` | `apps/forma-web/Cargo.toml` | RENAMED |
| `solidcraft-weld-curved` | `crates/weld-curved/Cargo.toml` | `forma-weld-curved` | same path | RENAMED |
| `solidcraft-window-gpu` | `crates/window-gpu/Cargo.toml` | `forma-window-gpu` | same path | RENAMED |
| `ui-kit-gallery` | `apps/ui-kit-gallery/Cargo.toml` | `ui-kit-gallery` | same path | NOT VERIFIED |
| `xtask` | `xtask/Cargo.toml` | `xtask` | same path | NOT VERIFIED |

## MCP catalogue

Server identity changed from `solidcraft` to `forma`. Tools are called by their existing names. Resource URIs remain literal identifiers. These discovery checks are in [the comparison script](../../scripts/verify-fork.py).

**Tools**  `find_commands`, `call_command`, `batch`, `run_script`, `inspect_design`, `measure`, `body_topology`, `screenshot`, `conjure_mode`, `pending`, `skill_reference`.

**Resources**  `solidcraft://design`, `solidcraft://selection`, `solidcraft://commands`.

**Templates**  `solidcraft://body/{name}`, `solidcraft://sketch/{name}`, `solidcraft://feature/{id}`, `solidcraft://command/{id}`, `solidcraft://skill/{skill}/{file}`.

**Prompts**  `model-part`, `edit-design`, `check-parameters`, `diagnose-feature`, `assembly-clearance`.


## Command coverage

75 command IDs have direct workflow evidence, including the two open and insert commands tested with STEP and IGES. The remaining 1,145 entries have schema comparison only in this table, including 42 placeholders. The separate geometry replay exercises further operations indirectly. Additional evidence comes from scripts in the book and regression suite that both builds saved and reopened without a feature error. Failure cases receive no coverage credit.

## Sketch

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `sketch.arc.center_point` | Center Point Arc | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/shell_regressions.rs` | same path | PRESERVED | Both builds saved and reopened [`blind_hole_in_long_d_profile.json`](../../examples/regressions/blind_hole_in_long_d_profile.json) |
| `sketch.arc.tangent` | Tangent Arc | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/offset_topology_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.arc.three_point` | 3-Point Arc | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/mesh_export_regressions.rs` | same path | PRESERVED | Passed in midsurface_stiffened_panel.json |
| `sketch.arc3d` | 3D Arc | `crates/engine/src/cmd/sketch_3d.rs` | `crates/engine/tests/sketch3d_profiles.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.auto_constrain` | AutoConstrain | `crates/engine/src/cmd/sketch_constraints.rs` | `crates/engine/tests/sketch_analysis.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.auto_constrain_from_datum` | AutoConstrain from Datum | `crates/engine/src/cmd/sketch_constraints.rs` | `crates/engine/tests/unit/schema/sketch_constraints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.auto_project` | Auto-Project Edges on Reference | `crates/engine/src/cmd/sketch_project.rs` | `crates/engine/tests/unit/schema/sketch_project_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.blend_curve` | Blend Curve | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/offset_topology_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.break` | Break | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/loft_centerline_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.break_link` | Break Link | `crates/engine/src/cmd/sketch_project.rs` | `crates/engine/tests/unit/cmd/sketch_fuzz_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.brush_3d` | 3D Brush | `crates/engine/src/cmd/sketch_3d/ink.rs` | `crates/engine/src/cmd/sketch_3d_frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.cancel` | Cancel Sketch | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/profile_fallback_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.centerline` | Centerline | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.chain` | Chain | `crates/engine/src/cmd/sketch.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.chamfer.distance_angle` | Distance and Angle Chamfer | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.chamfer.equal_distance` | Equal Distance Chamfer | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/sketch_fuzz_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.chamfer.two_distance` | Two Distance Chamfer | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.circle.center` | Center Diameter Circle | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/mesh_export_regressions.rs` | same path | PRESERVED | Passed in bracket.json |
| `sketch.circle.three_point` | 3-Point Circle | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.circle.three_tangent` | 3-Tangent Circle | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.circle.two_point` | 2-Point Circle | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.circle.two_tangent` | 2-Tangent Circle | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.conic` | Conic Curve | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/offset_chain_tangent_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.constrainer` | Sketch Constrainer | `crates/engine/src/cmd/sketch_constraints.rs` | `crates/engine/tests/unit/cmd/sketch_fuzz_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.constraint.along_axis` | Along Axis | `crates/engine/src/cmd/sketch_3d.rs` | `crates/engine/tests/unit/schema/sketch_3d_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.constraint.coincident` | Coincident | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/sketch_drag_target.rs` | same path | PRESERVED | Passed in drawing_m2.json |
| `sketch.constraint.collinear` | Collinear | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/sketch_axis_ref_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.constraint.concentric` | Concentric | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/sketch_axis_ref_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.constraint.curvature` | Curvature | `crates/engine/src/cmd/sketch_constraints.rs` | `crates/engine/tests/unit/cmd/sketch_fuzz_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.constraint.equal` | Equal | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/sketch_drag_target.rs` | same path | PRESERVED | Both builds saved and reopened [`face_sketch_after_two_sizes_change.json`](../../examples/regressions/face_sketch_after_two_sizes_change.json) |
| `sketch.constraint.fix` | Fix/Unfix | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/sketch_drag_target.rs` | same path | PRESERVED | Passed in midsurface_isogrid_drafted.json |
| `sketch.constraint.horizontal` | Horizontal | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/schema/coverage_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`face_sketch_after_two_sizes_change.json`](../../examples/regressions/face_sketch_after_two_sizes_change.json) |
| `sketch.constraint.horizontal_vertical` | Horizontal/Vertical | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/sketch_drag_target.rs` | same path | PRESERVED | Passed in drawing_m2.json |
| `sketch.constraint.midpoint` | MidPoint | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/sketch_drag_target.rs` | same path | PRESERVED | Both builds saved and reopened [`face_sketch_after_two_sizes_change.json`](../../examples/regressions/face_sketch_after_two_sizes_change.json) |
| `sketch.constraint.on_plane` | On Plane | `crates/engine/src/cmd/sketch_3d.rs` | `crates/engine/tests/unit/cmd/gears_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.constraint.parallel` | Parallel | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/sketch_drag_target.rs` | same path | PRESERVED | Both builds saved and reopened [`face_sketch_after_two_sizes_change.json`](../../examples/regressions/face_sketch_after_two_sizes_change.json) |
| `sketch.constraint.perpendicular` | Perpendicular | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/sketch_axis_ref_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.constraint.polygon` | Polygon | `crates/engine/src/cmd/sketch_constraints.rs` | `crates/engine/tests/unit/schema/sketch_constraints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.constraint.symmetry` | Symmetry | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/sketch_axis_ref_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.constraint.tangent` | Tangent | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/offset_chain_tangent_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.constraint.vertical` | Vertical | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/schema/sketch_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`face_sketch_after_two_sizes_change.json`](../../examples/regressions/face_sketch_after_two_sizes_change.json) |
| `sketch.construction` | Normal/Construction | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/hole_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.construction_line` | Construction Line | `crates/engine/src/cmd/sketch_construction.rs` | `crates/engine/tests/unit/cmd/offset_topology_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.construction_line.angle` | Construction Line at Angle | `crates/engine/src/cmd/sketch_construction.rs` | `crates/engine/src/cmd/sketch_infinite_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.construction_line.bisector` | Angle Bisector | `crates/engine/src/cmd/sketch_construction.rs` | `crates/engine/src/cmd/sketch_infinite_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.construction_line.horizontal` | Horizontal Construction Line | `crates/engine/src/cmd/sketch_construction.rs` | `crates/engine/tests/unit/cmd/offset_topology_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.construction_line.parallel` | Parallel Construction Line | `crates/engine/src/cmd/sketch_construction.rs` | `crates/engine/src/cmd/sketch_infinite_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.construction_line.perpendicular` | Perpendicular Construction Line | `crates/engine/src/cmd/sketch_construction.rs` | `crates/engine/src/cmd/sketch_infinite_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.construction_line.tangent_at` | Tangent at Curve Point | `crates/engine/src/cmd/sketch_construction.rs` | `crates/engine/src/cmd/sketch_infinite_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.construction_line.tangent_external` | Tangent through External Point | `crates/engine/src/cmd/sketch_construction.rs` | `crates/engine/src/cmd/sketch_infinite_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.construction_line.tangent_two` | Common Tangent | `crates/engine/src/cmd/sketch_construction.rs` | `crates/engine/src/cmd/sketch_infinite_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.construction_line.vertical` | Vertical Construction Line | `crates/engine/src/cmd/sketch_construction.rs` | `crates/engine/src/cmd/sketch_constraints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.copy` | Copy Sketch Entities | `crates/engine/src/cmd/sketch_clipboard.rs` | `crates/engine/tests/unit/cmd/sketch_clipboard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.create` | Create Sketch | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/mesh_export_regressions.rs` | same path | PRESERVED | Passed in bracket.json |
| `sketch.create3d` | 3D Sketch | `crates/engine/src/cmd/sketch_3d.rs` | `crates/engine/tests/sketch3d_profiles.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.crosshairs` | Coordinate Crosshairs | `crates/engine/src/cmd/sketch_construction.rs` | `crates/engine/src/cmd/sketch_infinite_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.cut` | Cut Sketch Entities | `crates/engine/src/cmd/sketch_clipboard.rs` | `crates/engine/tests/unit/cmd/sketch_clipboard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.delete` | Delete Sketch Entities | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/hole_callout_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.detach_point` | Detach Sketch Point | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/offset_edit_guard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.dimension` | Sketch Dimension | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/sketch_drag_target.rs` | same path | PRESERVED | Passed in drawing_m2.json |
| `sketch.dimension_text` | Move Dimension Text | `crates/engine/src/cmd/sketch.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.drag` | Drag Sketch Geometry | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/sketch_analysis.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.drag_end` | End Sketch Drag | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/sketch_drag_target.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.draw.dimensioned` | Draw Dimensioned Sketch Geometry | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.drawing_bounds` | Drawing Size | `crates/engine/src/cmd/sketch_import.rs` | `crates/engine/src/schema/sketch_import_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.edit` | Edit Sketch | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/hole_callout_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.edit_ink` | Edit Stroke | `crates/engine/src/cmd/sketch_3d/ink.rs` | `crates/ui-egui/tests/scenarios/brush_3d.json` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.edit_text` | Edit Text | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/sketch_analysis.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.ellipse` | Ellipse | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/sketch_analysis.rs` | same path | PRESERVED | Both builds saved and reopened [`front_triangle_hull_triangle.json`](../../examples/regressions/front_triangle_hull_triangle.json) |
| `sketch.equation_curve` | Equation Curve | `crates/engine/src/cmd/sketch_equation.rs` | `crates/engine/tests/unit/schema/sketch_equation_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`equation-circle.json`](../../docs/book/scripts/equation-circle.json) |
| `sketch.equation_curve.edit` | Edit Equation Curve | `crates/engine/src/cmd/sketch_equation.rs` | `crates/engine/tests/unit/schema/sketch_equation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.erase_ink` | Erase Stroke | `crates/engine/src/cmd/sketch_3d/ink.rs` | `crates/engine/src/cmd/sketch_3d_frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.export_dxf` | Save As DXF | `crates/engine/src/cmd/sketch_import.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.export_svg` | Save As SVG | `crates/engine/src/cmd/sketch_import.rs` | `crates/engine/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.extend` | Extend | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/offset_edit_guard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.fillet` | Fillet | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/offset_edit_guard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.finish` | Finish Sketch | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/mesh_export_regressions.rs` | same path | PRESERVED | Passed in bracket.json |
| `sketch.finish_auto_constrain` | Finish with AutoConstrain | `crates/engine/src/cmd/sketch_constraints.rs` | `crates/engine/tests/unit/schema/sketch_constraints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.fit_curves_to_section` | Fit Curves to Mesh Section | `crates/engine/src/cmd/sketch_project.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.freeze_link` | Freeze Link | `crates/engine/src/cmd/sketch_links.rs` | `crates/engine/tests/unit/schema/sketch_links_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.glyphs` | Constraint Glyphs | `crates/engine/src/cmd/sketch_constraints.rs` | `crates/engine/tests/unit/cmd/sketch_redundant_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.include_3d` | Include 3D Geometry | `crates/engine/src/cmd/sketch_project.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.infinite` | Infinite Line | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/sketch_trim_path_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.insert_airfoil` | Insert Airfoil | `crates/engine/src/cmd/sketch_import.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.insert_dxf` | Insert DXF | `crates/engine/src/cmd/sketch_import.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.insert_svg` | Insert SVG | `crates/engine/src/cmd/sketch_import.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.inspect` | Inspect Sketch | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/sketch3d_profiles.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.intersect` | Intersect | `crates/engine/src/cmd/sketch_project.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.intersection_curve` | Intersection Curve | `crates/engine/src/cmd/sketch_project.rs` | `crates/engine/tests/unit/schema/sketch_project_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.isoparametric_curve` | Isoparametric Curve | `crates/engine/src/cmd/sketch_project.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.line` | Line | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/mesh_export_regressions.rs` | same path | PRESERVED | Passed in bracket.json |
| `sketch.line.midpoint` | Midpoint Line | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.line3d` | 3D Line | `crates/engine/src/cmd/sketch_3d.rs` | `crates/engine/tests/sketch3d_profiles.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.link_visibility` | Show/Hide Projection | `crates/engine/src/cmd/sketch_links.rs` | `crates/engine/tests/unit/schema/sketch_links_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.loose_ends` | Loose Ends | `crates/engine/src/cmd/sketch_ends.rs` | `crates/engine/tests/unit/cmd/sketch_ends_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.loose_ends.tie` | Tie Loose Ends | `crates/engine/src/cmd/sketch_ends.rs` | `crates/engine/tests/unit/cmd/sketch_ends_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.merge_lines` | Merge Lines | `crates/engine/src/cmd/sketch_merge_lines.rs` | `crates/engine/src/cmd/sketch_merge_lines_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.mirror` | Mirror | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/sketch_fuzz_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.move` | Move/Copy Sketch Entities | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/offset_ends_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.move3d` | Move 3D Point | `crates/engine/src/cmd/sketch_3d.rs` | `crates/engine/tests/unit/cmd/offset_plane_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.move_ink` | Move Brush Stroke | `crates/engine/src/cmd/sketch_3d/ink.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.move_point` | Drag Sketch Point | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/lineage_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.move_points` | Move Sketch Points | `crates/engine/src/cmd/sketch.rs` | `crates/engine/src/cmd/sketch_constraints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.offset` | Offset | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/sketch_analysis.rs` | same path | PRESERVED | Passed in sensor_enclosure.json |
| `sketch.offset.break` | Break Offset Association | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/offset_edit_guard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.options` | Sketch Palette Options | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/sketch3d_profiles.rs` | same path | PRESERVED | Both builds saved and reopened [`equation-helix.json`](../../docs/book/scripts/equation-helix.json) |
| `sketch.paste` | Paste Sketch Entities | `crates/engine/src/cmd/sketch_clipboard.rs` | `crates/engine/tests/unit/cmd/sketch_clipboard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.paste_ink` | Paste Strokes | `crates/engine/src/cmd/sketch_3d/ink.rs` | `crates/engine/src/cmd/sketch_3d_frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.pattern.circular` | Circular Pattern | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/sketch_fuzz_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.pattern.rectangular` | Rectangular Pattern | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.point` | Point | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/hole_callout_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`face_sketch_after_two_sizes_change.json`](../../examples/regressions/face_sketch_after_two_sizes_change.json) |
| `sketch.point.divide` | Divide Curve | `crates/engine/src/cmd/sketch_divide.rs` | `crates/engine/tests/unit/cmd/sketch_divide_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.point3d` | 3D Point | `crates/engine/src/cmd/sketch_3d.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.polygon.circumscribed` | Circumscribed Polygon | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.polygon.edge` | Edge Polygon | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.polygon.inscribed` | Inscribed Polygon | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.project` | Project | `crates/engine/src/cmd/sketch_project.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | PRESERVED | Passed in sensor_enclosure.json |
| `sketch.project_to_surface` | Project To Surface | `crates/engine/src/cmd/sketch_project.rs` | `crates/engine/tests/unit/schema/sketch_project_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.rectangle.center` | Center Rectangle | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | PRESERVED | Passed in sensor_enclosure.json |
| `sketch.rectangle.edge_center` | Edge Center Rectangle | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/sketch_rect_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.rectangle.rounded` | Rounded Rectangle | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/shell_regressions.rs` | same path | PRESERVED | Both builds saved and reopened [`cut_whole_face_after_bottom_chamfer.json`](../../examples/regressions/cut_whole_face_after_bottom_chamfer.json) |
| `sketch.rectangle.three_point` | 3-Point Rectangle | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.rectangle.two_point` | 2-Point Rectangle | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/mesh_export_regressions.rs` | same path | PRESERVED | Both builds saved and reopened [`hem.json`](../../docs/book/scripts/hem.json) |
| `sketch.redefine` | Redefine Sketch Plane | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.references` | Sketch References | `crates/engine/src/cmd/sketch_links.rs` | `crates/engine/tests/unit/cmd/sketch_placed_link_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.remove_link` | Remove Projection | `crates/engine/src/cmd/sketch_links.rs` | `crates/engine/tests/unit/schema/sketch_links_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.repair_link` | Repair Link | `crates/engine/src/cmd/sketch_links.rs` | `crates/engine/tests/unit/schema/sketch_links_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.replace` | Replace Sketch | `crates/engine/src/cmd/sketch_clipboard.rs` | `crates/engine/tests/unit/cmd/sketch_clipboard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.resume_link` | Resume Link | `crates/engine/src/cmd/sketch_links.rs` | `crates/engine/tests/unit/schema/sketch_links_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.scale` | Sketch Scale | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/sketch_fuzz_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.scale_ink` | Scale Strokes | `crates/engine/src/cmd/sketch_3d/ink.rs` | `crates/engine/src/cmd/sketch_3d_frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.slot.arc_center` | Center Point Arc Slot | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.slot.arc_three_point` | Three Point Arc Slot | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/sketch_fuzz_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.slot.center_point` | Center Point Slot | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/sketch_circle_edge_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.slot.center_to_center` | Center to Center Slot | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`chamfer_curved_holder_top_lip.json`](../../examples/regressions/chamfer_curved_holder_top_lip.json) |
| `sketch.slot.overall` | Overall Slot | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/unit/cmd/hole_stacks_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.snap` | Snap Inference | `crates/engine/src/cmd/sketch_constraints.rs` | `crates/engine/tests/unit/cmd/sketch_perf_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.solve` | Solve Sketch | `crates/engine/src/cmd/sketch.rs` | `crates/engine/tests/sketch_analysis.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.spline.control_knots` | Control Point Spline with Knots | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/offset_chain_tangent_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.spline.control_point` | Control Point Spline | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`spline_arc_seam_join_tongue.json`](../../examples/regressions/spline_arc_seam_join_tongue.json) |
| `sketch.spline.control_point_5` | Control Point Spline (Degree 5) | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.spline.control_polygon` | Add Control Polygon | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/sketch_clipboard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.spline.fit_point` | Fit Point Spline | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/shell_regressions.rs` | same path | PRESERVED | Both builds saved and reopened [`loft_join_carved_top_on_slab.json`](../../examples/regressions/loft_join_carved_top_on_slab.json) |
| `sketch.spline.fit_tolerance` | Fit Spline Within Tolerance | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/sketch_fit_tolerance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.spline.handles` | Add Tangent Handles | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/offset_edit_guard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.spline.insert_point` | Add Spline Point | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/offset_edit_guard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.spline.remove_point` | Remove Spline Point | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/unit/cmd/offset_edit_guard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.spline.reset_handles` | Reset Tangent Handles | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/src/cmd/sketch_constraints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.spline.reverse` | Reverse Spline Direction | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/src/cmd/sketch_modify_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.spline3d` | 3D Spline | `crates/engine/src/cmd/sketch_3d.rs` | `crates/engine/tests/unit/cmd/loft_rails_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.spline3d.control_point` | 3D Control Point Spline | `crates/engine/src/cmd/sketch_3d.rs` | `crates/engine/tests/unit/cmd/surface_offset_curve_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.spun_profile` | Spun Profile | `crates/engine/src/cmd/sketch_project.rs` | `crates/engine/tests/unit/schema/sketch_project_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.text` | Text | `crates/engine/src/cmd/sketch_create.rs` | `crates/engine/tests/sketch_analysis.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.toggle_diameter` | Toggle Radius / Diameter | `crates/engine/src/cmd/sketch_constraints.rs` | `crates/engine/tests/unit/schema/sketch_constraints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.toggle_driven` | Toggle Driven Dimension | `crates/engine/src/cmd/sketch_constraints.rs` | `crates/engine/tests/unit/cmd/sketch_circle_edge_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.transform` | Transform | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/schema/sketch_modify_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.trim` | Trim | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/offset_edit_guard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.trim.path` | Trim Along Path | `crates/engine/src/cmd/sketch_modify.rs` | `crates/engine/tests/unit/cmd/offset_edit_guard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.unlink_curve_group` | Unlink Curve From Constraint Group | `crates/engine/src/cmd/sketch.rs` | `crates/engine/src/cmd/sketch_constraints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.update_references` | Update References | `crates/engine/src/cmd/sketch_links.rs` | `crates/engine/tests/unit/cmd/sketch_placed_link_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Additional runtime commands

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `annotation.begin` | Annotate | `crates/engine/src/cmd/annotation_mode.rs` | `crates/engine/src/cmd/drawing_gdt_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.cancel` | Cancel Annotate | `crates/engine/src/cmd/annotation_mode.rs` | `crates/engine/src/cmd/drawing_gdt_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.check` | Check Annotations | `crates/engine/src/cmd/annotation_check.rs` | `crates/engine/tests/unit/naming_history_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.choices` | Annotation Choices | `crates/engine/src/cmd/annotation.rs` | `crates/engine/src/cmd/drawing_gdt_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.datum.add` | Add Model Datum Feature | `crates/engine/src/cmd/annotation.rs` | `crates/engine/src/cmd/drawing_gdt_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.datum.delete` | Delete Model Datum Feature | `crates/engine/src/cmd/annotation.rs` | `crates/engine/src/cmd/drawing_gdt_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.datum.edit` | Edit Model Datum Feature | `crates/engine/src/cmd/annotation.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.datum.inspect` | Inspect Model Datum Feature | `crates/engine/src/cmd/annotation.rs` | `crates/ui-egui/src/copy_read_audit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.finish` | Finish Annotate | `crates/engine/src/cmd/annotation_mode.rs` | `crates/engine/src/cmd/drawing_gdt_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.frame.add` | Add Model Feature Control Frame | `crates/engine/src/cmd/annotation.rs` | `crates/engine/src/cmd/drawing_gdt_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.frame.delete` | Delete Model Feature Control Frame | `crates/engine/src/cmd/annotation.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.frame.edit` | Edit Model Feature Control Frame | `crates/engine/src/cmd/annotation.rs` | `crates/engine/src/cmd/drawing_gdt_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.frame.inspect` | Inspect Model Feature Control Frame | `crates/engine/src/cmd/annotation.rs` | `crates/engine/src/cmd/drawing_gdt_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.list` | List Annotations | `crates/engine/src/cmd/annotation.rs` | `crates/engine/tests/unit/naming_history_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.plane.add` | Add Annotation Plane | `crates/engine/src/cmd/annotation.rs` | `crates/engine/tests/unit/cmd/notes_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.plane.delete` | Delete Annotation Plane | `crates/engine/src/cmd/annotation.rs` | `crates/engine/tests/unit/cmd/notes_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.plane.edit` | Edit Annotation Plane | `crates/engine/src/cmd/annotation.rs` | `crates/ui-egui/src/joint_browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.plane.list` | List Annotation Planes | `crates/engine/src/cmd/annotation.rs` | `crates/engine/tests/unit/cmd/notes_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `annotation.standard` | Set Annotation Standard | `crates/engine/src/cmd/annotation.rs` | `crates/engine/src/cmd/drawing_gdt_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assemble.begin` | Assemble Mode | `crates/engine/src/cmd/assemble_mode.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assemble.cancel` | Cancel Assemble | `crates/engine/src/cmd/assemble_mode.rs` | `crates/engine/src/cmd/mode_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assemble.finish` | Finish Assemble | `crates/engine/src/cmd/assemble_mode.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assembly.drag_scope` | Drag Scope | `crates/engine/src/cmd/drag_scope.rs` | `crates/ui-egui/src/occurrence_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assembly.intended_contact.add` | Mark Contact Intended | `crates/engine/src/cmd/intended_contacts.rs` | `crates/engine/src/cmd/interference_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assembly.intended_contact.list` | List Intended Contacts | `crates/engine/src/cmd/intended_contacts.rs` | `crates/engine/src/cmd/interference_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assembly.intended_contact.remove` | Remove Intended Contact | `crates/engine/src/cmd/intended_contacts.rs` | `crates/engine/src/cmd/interference_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assembly.propagate` | Propagate Changes | `crates/engine/src/cmd/where_used.rs` | `crates/engine/tests/unit/schema/where_used_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assembly.stability` | Stability | `crates/engine/src/cmd/assembly_stability.rs` | `crates/engine/tests/unit/cmd/assembly_stability_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `bend_note.delete` | Delete Bend Note | `crates/engine/src/cmd/bend_notes.rs` | `crates/engine/src/cmd/drawing_view_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `bend_note.list` | List Bend Notes | `crates/engine/src/cmd/bend_notes.rs` | `crates/engine/src/cmd/sheet_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `bend_note.place` | Move Bend Note | `crates/engine/src/cmd/bend_notes.rs` | `crates/engine/src/cmd/sheet_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `body.mass` | Include in Mass | `crates/engine/src/cmd/component.rs` | `crates/engine/src/cmd/component_properties_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `body.triangle_edges` | Triangle Edges | `crates/engine/src/cmd/component.rs` | `crates/engine/src/cmd/component_properties_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.expand_visible` | Expand All Visible | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.show_all` | Show All | `crates/engine/src/cmd/browser.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.show_hidden_at` | Show Hidden Body Under Cursor | `crates/engine/src/cmd/browser.rs` | `crates/ui-egui/src/select_other_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.swap_visibility` | Swap Shown and Hidden | `crates/engine/src/cmd/browser.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.link_mode` | Change Link Mode | `crates/engine/src/cmd/component_link.rs` | `crates/engine/tests/unit/cmd/sdf_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.mirror` | Mirror Components | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/free_occurrences_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.save_part` | Save as Part File | `crates/engine/src/cmd/split_files.rs` | `crates/engine/src/cmd/split_files_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.set_color` | Component Color | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/schema/component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.set_link_parameters` | Set Link Parameters | `crates/engine/src/cmd/component_link.rs` | `crates/engine/tests/unit/cmd/generator_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.split_all` | Split into Part Files | `crates/engine/src/cmd/split_files.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `config.rebuild_all` | Rebuild All Configurations | `crates/engine/src/cmd/config.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `document.certify_geometry` | Certify Geometry | `crates/engine/src/cmd/browser.rs` | `crates/engine/src/cmd/sheet_dxf_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.center_circle.add` | Add Center Circle | `crates/engine/src/cmd/drawing_centre_circle.rs` | `crates/engine/src/cmd/drawing_centre_mark_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.center_circle.edit` | Edit Center Circle | `crates/engine/src/cmd/drawing_centre_circle.rs` | `crates/engine/src/cmd/drawing_centre_mark_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.center_circle.inspect` | Inspect Center Circle | `crates/engine/src/cmd/drawing_centre_circle.rs` | `crates/engine/src/cmd/drawing_centre_mark_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.center_circle.remove` | Remove Center Circle | `crates/engine/src/cmd/drawing_centre_circle.rs` | `crates/engine/src/cmd/drawing_centre_mark_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.center_marks.from_holes` | Add Center Marks from Holes | `crates/engine/src/cmd/drawing_centre_circle.rs` | `crates/engine/src/cmd/drawing_centre_mark_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.centre_line` | Center Line | `crates/engine/src/cmd/drawing_ui.rs` | `crates/ui-egui/src/drawing_sheet_page_tests.rs` | same path | NOT VERIFIED | Planned, issue #19942 |
| `drawing.dimension.attach` | Attach Drawing Dimension | `crates/engine/src/cmd/drawing_dimension.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.dimension.snaps` | Drawing Dimension Snaps | `crates/engine/src/cmd/drawing_dimension.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.dimension_spacing.set` | Set Dimension Spacing | `crates/engine/src/cmd/drawing_dimension.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.gdt.choices` | GD&T Choices | `crates/engine/src/cmd/drawing_gdt.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.gdt.datum.add` | Add Datum Feature | `crates/engine/src/cmd/drawing_gdt.rs` | `crates/engine/tests/unit/cmd/drawing_object_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.gdt.datum.edit` | Edit Datum Feature | `crates/engine/src/cmd/drawing_gdt.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.gdt.datum.inspect` | Inspect Datum Feature | `crates/engine/src/cmd/drawing_gdt.rs` | `crates/ui-egui/src/copy_read_audit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.gdt.datum.remove` | Remove Datum Feature | `crates/engine/src/cmd/drawing_gdt.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.gdt.frame.add` | Add Feature Control Frame | `crates/engine/src/cmd/drawing_gdt.rs` | `crates/engine/tests/unit/cmd/drawing_object_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.gdt.frame.edit` | Edit Feature Control Frame | `crates/engine/src/cmd/drawing_gdt.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.gdt.frame.inspect` | Inspect Feature Control Frame | `crates/engine/src/cmd/drawing_gdt.rs` | `crates/ui-egui/src/copy_read_audit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.gdt.frame.remove` | Remove Feature Control Frame | `crates/engine/src/cmd/drawing_gdt.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.gdt.standard` | Set GD&T Standard | `crates/engine/src/cmd/drawing_gdt.rs` | `crates/engine/src/cmd/drawing_dimension_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.hardware_callout.add` | Add Hardware Callout | `crates/engine/src/cmd/drawing_hardware_callout.rs` | `crates/engine/src/cmd/drawing_hardware_callout_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.object.move` | Move on Sheet | `crates/engine/src/cmd/drawing_object.rs` | `crates/engine/tests/unit/cmd/drawing_object_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.open_file` | Open Drawing File | `crates/engine/src/cmd/drawing_file.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.save_file` | Save Drawing to File | `crates/engine/src/cmd/drawing_file.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.symbol.place` | Place Symbol | `crates/engine/src/cmd/drawing_symbol.rs` | `crates/engine/src/cmd/drawing_check_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.symbol.placed.delete` | Delete Placed Symbol | `crates/engine/src/cmd/drawing_symbol.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.symbol.placed.edit` | Edit Placed Symbol | `crates/engine/src/cmd/drawing_symbol.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.symbol.placed.inspect` | Inspect Placed Symbol | `crates/engine/src/cmd/drawing_symbol.rs` | `crates/ui-egui/src/copy_read_audit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.template.import` | Import Drawing Template | `crates/engine/src/cmd/drawing_template_import.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `engine.script_types` | Script Types | `crates/engine/src/cmd/inspect.rs` | `crates/engine/src/script_api_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.apps` | Send to App Targets | `crates/engine/src/cmd/file.rs` | `crates/engine/src/schema/apps_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.export_face_dxf` | Export Face as DXF | `crates/engine/src/cmd/face_dxf.rs` | `crates/engine/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.locks` | Design File Locks | `crates/engine/src/cmd/file_locks.rs` | `crates/engine/tests/unit/schema/file_locks_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.package` | Package | `crates/engine/src/cmd/file.rs` | `crates/engine/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.save_all` | Save All | `crates/engine/src/cmd/file.rs` | `crates/mcp/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.send_to_app` | Send to App | `crates/engine/src/cmd/file.rs` | `crates/engine/src/schema/apps_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.verify_export` | Verify Export | `crates/engine/src/cmd/export_stamp.rs` | `crates/engine/src/cmd/drawing_export_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.edit_face` | Convert to Freeform | `crates/engine/src/cmd/edit_face.rs` | `crates/engine/src/cmd/edit_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.extrude` | Form Extrude | `crates/engine/src/cmd/forms_prototype.rs` | `crates/ui-egui/src/environment_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.detach_surface` | Make Independent Form | `crates/engine/src/cmd/forms_prototype.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.freeze` | Freeze Form Points | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.isolate` | Show Only This Form | `crates/engine/src/cmd/forms_prototype.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.make_circular` | Make Form Circular | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/edit_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.make_symmetric` | Make Form Symmetric | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.pull` | Pull Form onto Body | `crates/engine/src/cmd/forms_prototype.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.smooth` | Smooth Form | `crates/engine/src/cmd/forms_prototype.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.end_plate` | Endplate Connector | `crates/engine/src/cmd/frame_end_plate.rs` | `crates/engine/src/cmd/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.end_plate.inspect` | Inspect Endplate Connector | `crates/engine/src/cmd/frame_end_plate.rs` | `crates/engine/src/cmd/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.end_plate.split` | Split Endplate Connector | `crates/engine/src/cmd/frame_end_plate.rs` | `crates/engine/src/cmd/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.joint_plate` | Joint Plate | `crates/engine/src/cmd/frame_joint_plate.rs` | `crates/engine/src/cmd/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.joint_plate.check` | Joint Plate Checks | `crates/engine/src/cmd/frame_joint_plate.rs` | `crates/engine/src/cmd/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `gear.edit` | Edit Gear | `crates/engine/src/cmd/gears.rs` | `crates/engine/tests/unit/cmd/config_style_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `gear.insert` | Insert Gear | `crates/engine/src/cmd/gears.rs` | `crates/engine/tests/unit/cmd/config_style_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `generator.check` | Check Generator | `crates/engine/src/cmd/generator.rs` | `crates/engine/tests/unit/cmd/generator_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `generator.code` | Print Ordering Code | `crates/engine/src/cmd/generator.rs` | `crates/engine/tests/unit/cmd/generator_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `generator.insert` | Insert Part From Ordering Code | `crates/engine/src/cmd/generator.rs` | `crates/engine/tests/unit/cmd/generator_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `generator.list` | List Generators | `crates/engine/src/cmd/generator.rs` | `crates/engine/tests/unit/cmd/generator_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `generator.parse` | Read Ordering Code | `crates/engine/src/cmd/generator.rs` | `crates/engine/tests/unit/cmd/generator_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `generator.template` | Try Code Template | `crates/engine/src/cmd/generator.rs` | `crates/engine/tests/unit/cmd/generator_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.control_net` | Control Net Analysis | `crates/engine/src/cmd/control_net.rs` | `crates/engine/tests/unit/cmd/control_net_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.control_net_check` | Check Control Net | `crates/engine/src/cmd/control_net.rs` | `crates/engine/tests/unit/cmd/control_net_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.distance_to_body` | Distance to Body | `crates/engine/src/cmd/inspect.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.face_kernel_info` | Face Kernel Info | `crates/engine/src/cmd/inspect.rs` | `crates/engine/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.fastener_rationalize` | Rationalize Fasteners | `crates/engine/src/cmd/fastener_rationalize.rs` | `crates/engine/tests/unit/cmd/fastener_rationalize_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.free_occurrences` | Free Occurrences | `crates/engine/src/cmd/free_occurrences.rs` | `crates/engine/tests/unit/cmd/free_occurrences_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.holes` | Inspect Holes | `crates/engine/src/cmd/holes.rs` | `crates/engine/tests/unit/cmd/holes_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.machinability` | Check Machinability | `crates/engine/src/cmd/machinability.rs` | `crates/engine/tests/unit/cmd/machinability_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.overhang` | Overhang Analysis | `crates/engine/src/cmd/surface_analysis.rs` | `crates/engine/tests/unit/schema/surface_analysis_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.overhang.report` | Measure Overhangs | `crates/engine/src/cmd/surface_analysis.rs` | `crates/engine/tests/unit/schema/surface_analysis_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.surface_types` | Surface Types | `crates/engine/src/cmd/inspect.rs` | `crates/engine/src/view_display_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.sweep_clearance` | Sweep Clearance | `crates/engine/src/cmd/sweep_clearance.rs` | `crates/engine/tests/unit/cmd/sweep_clearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.thickness` | Thickness Analysis | `crates/engine/src/cmd/surface_analysis.rs` | `crates/ui-egui/src/copy_read_audit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.tolerance_stack` | Tolerance Stackup | `crates/engine/src/cmd/tolerance_stack.rs` | `crates/engine/tests/unit/cmd/tolerance_stack_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.where_used` | Where Used | `crates/engine/src/cmd/where_used.rs` | `crates/engine/tests/unit/schema/where_used_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.create` | New Library | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.entry.add` | Add Library Entry | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.entry.copy` | Copy Library Entry | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.entry.edit` | Change Library Entry | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.entry.favorite` | Star Library Entry | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.entry.list` | List Library Entries | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.entry.picks` | List Starred and Recent Library Entries | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.entry.remove` | Remove Library Entry | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.entry.status` | Check Library Copies | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.entry.update` | Update from Library | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.places.add` | Add Library Place | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.places.list` | List Library Places | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.places.refresh` | Rescan Library Places | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.places.remove` | Remove Library Place | `crates/engine/src/cmd/libraries.rs` | `crates/engine/src/cmd/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.places.set` | Change Library Place | `crates/engine/src/cmd/libraries.rs` | `crates/engine/src/cmd/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `markup.add` | Add Markup | `crates/engine/src/cmd/markups.rs` | `crates/engine/src/cmd/markups_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `markup.delete` | Delete Markup | `crates/engine/src/cmd/markups.rs` | `crates/engine/src/cmd/markups_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `markup.edit` | Edit Markup | `crates/engine/src/cmd/markups.rs` | `crates/engine/src/cmd/markups_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `markup.image` | Markup Picture | `crates/engine/src/cmd/markups.rs` | `crates/engine/src/cmd/markups_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `markup.list` | List Markups | `crates/engine/src/cmd/markups.rs` | `crates/engine/src/cmd/markups_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `markup.reject` | Reject Markup | `crates/engine/src/cmd/markups.rs` | `crates/engine/src/cmd/markups_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `markup.reopen` | Reopen Markup | `crates/engine/src/cmd/markups.rs` | `crates/engine/src/cmd/markups_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `markup.reply` | Reply to Markup | `crates/engine/src/cmd/markups.rs` | `crates/engine/src/cmd/markups_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `markup.resolve` | Resolve Markup | `crates/engine/src/cmd/markups.rs` | `crates/engine/src/cmd/markups_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `model.control_net` | Read Control Net | `crates/engine/src/cmd/control_net.rs` | `crates/engine/tests/unit/cmd/control_net_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `model.select` | Find Faces or Edges | `crates/engine/src/cmd/model_select.rs` | `crates/engine/src/cmd/model_select_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `motion.load_case` | Part Load Case | `crates/engine/src/cmd/motion_load_case.rs` | `crates/engine/src/cmd/motion_load_case_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `named_selection.apply` | Select Named Selection | `crates/engine/src/cmd/named_selection.rs` | `crates/engine/tests/unit/cmd/named_selection_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `named_selection.delete` | Delete Named Selection | `crates/engine/src/cmd/named_selection.rs` | `crates/engine/tests/unit/cmd/named_selection_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `named_selection.list` | List Named Selections | `crates/engine/src/cmd/named_selection.rs` | `crates/engine/tests/unit/cmd/named_selection_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `named_selection.rename` | Rename Named Selection | `crates/engine/src/cmd/named_selection.rs` | `crates/engine/tests/unit/cmd/named_selection_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `named_selection.save` | Save Named Selection | `crates/engine/src/cmd/named_selection.rs` | `crates/engine/tests/unit/cmd/named_selection_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `named_selection.update` | Update Named Selection | `crates/engine/src/cmd/named_selection.rs` | `crates/engine/tests/unit/cmd/named_selection_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `occurrence.enable` | Enable/Disable | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.group.assign` | Assign Parameter to Group | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/schema/parameters_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.group.create` | New Parameter Group | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/schema/parameters_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.group.delete` | Delete Parameter Group | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/schema/parameters_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.group.rename` | Rename Parameter Group | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/schema/parameters_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.name_driven` | Name Driven Dimension | `crates/engine/src/cmd/parameters.rs` | `crates/engine/src/cmd/parameters_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parts.hole_size` | Size for a Hole | `crates/engine/src/cmd/parts.rs` | `crates/engine/tests/unit/schema/parts_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.last_failure` | Plugin Last Failure | `crates/engine/src/cmd/plugin.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.screen` | Plugin Screen | `crates/engine/src/cmd/plugin.rs` | `crates/engine/tests/unit/cmd/lineage_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.screen_run` | Run Plugin Screen | `crates/engine/src/cmd/plugin.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.screens` | List Plugin Screens | `crates/engine/src/cmd/plugin.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `route.accept` | Accept Cable Installation | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/motion_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `route.body` | Cable Body | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/motion_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `route.check` | Route Check | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `route.create` | New Cable Route | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/component_link_tree_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `route.delete` | Delete Cable Route | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `route.edit` | Edit Cable Route | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `route.list` | List Cable Routes | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/component_link_tree_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `select.dimensions_on_click` | Show Dimensions on Click | `crates/engine/src/cmd/edit.rs` | `crates/ui-egui/src/dimension_create_ui_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `select.parallel_edges` | Select Parallel Edges | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.bend_notes.add` | Bend Notes | `crates/engine/src/cmd/bend_notes.rs` | `crates/engine/src/cmd/drawing_view_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.jog` | Jog | `crates/engine/src/cmd/sheet.rs` | `crates/engine/tests/unit/cmd/sheet_surface_jog_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.blend_curve3d` | 3D Blend Curve | `crates/engine/src/cmd/sketch_3d.rs` | `crates/engine/tests/unit/schema/sketch_3d_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.constraint.pierce` | Pierce | `crates/engine/src/cmd/sketch_pierce.rs` | `crates/engine/tests/unit/cmd/sketch_pierce_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.dimension_tolerance` | Dimension Tolerance | `crates/engine/src/cmd/sketch.rs` | `crates/engine/src/cmd/drawing_gdt_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.group.close` | Close Group | `crates/engine/src/cmd/sketch_group.rs` | `crates/engine/tests/unit/schema/sketch_group_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.group.make` | Make Group | `crates/engine/src/cmd/sketch_group.rs` | `crates/engine/tests/unit/schema/sketch_group_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.group.open` | Edit Group Contents | `crates/engine/src/cmd/sketch_group.rs` | `crates/engine/tests/unit/schema/sketch_group_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.group.properties` | Group Properties | `crates/engine/src/cmd/sketch_group.rs` | `crates/engine/tests/unit/schema/sketch_group_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.group.ungroup` | Ungroup | `crates/engine/src/cmd/sketch_group.rs` | `crates/engine/tests/unit/schema/sketch_group_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.helix` | Helix | `crates/engine/src/cmd/sketch_helix.rs` | `crates/engine/tests/unit/cmd/sketch_helix_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sketch.set_color` | Sketch Color | `crates/engine/src/cmd/sketch.rs` | `crates/engine/src/view_display_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.cam` | Lift Cam | `crates/engine-app/src/lib.rs` | `crates/engine/tests/unit/cmd/cam_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.convert_blend` | Convert Fillet / Chamfer | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.living_hinge` | Living Hinge | `crates/engine/src/cmd/living_hinge.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.loft.handles` | Loft Handles | `crates/engine/src/cmd/loft_handles.rs` | `crates/engine/src/cmd/features_more_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.parting_draft` | Parting Draft | `crates/engine/src/cmd/parting_draft.rs` | `crates/engine/src/cmd/parting_draft_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.solid_sweep` | Solid Sweep | `crates/engine/src/cmd/solid_sweep.rs` | `crates/engine/tests/unit/cmd/solid_sweep_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.vertex_chamfer` | Vertex Chamfer | `crates/engine/src/cmd/vertex_chamfer.rs` | `crates/engine/tests/unit/cmd/vertex_chamfer_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.wedge` | Wedge | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/cmd/extrude_component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.edit_face` | Edit Face | `crates/engine/src/cmd/edit_face.rs` | `crates/engine/src/cmd/edit_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.from_net` | Surface from Net | `crates/engine/src/cmd/net_edits.rs` | `crates/engine/src/cmd/net_edits_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.loft.handles` | Surface Loft Handles | `crates/engine/src/cmd/loft_handles.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.rebuild` | Rebuild Surface | `crates/engine/src/cmd/net_edits.rs` | `crates/engine/src/cmd/net_edits_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.tspline` | T-spline Surface | `crates/engine/src/cmd/surface_tspline.rs` | `crates/engine/src/cmd/surface_tspline_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.tspline.merge` | Merge T-spline Squares | `crates/engine/src/cmd/surface_tspline.rs` | `crates/engine/src/cmd/surface_tspline_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.tspline.move_points` | Move T-spline Points | `crates/engine/src/cmd/surface_tspline.rs` | `crates/engine/src/cmd/surface_tspline_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.tspline.net` | Read T-spline Net | `crates/engine/src/cmd/surface_tspline.rs` | `crates/engine/src/cmd/surface_tspline_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.tspline.split` | Split T-spline Squares | `crates/engine/src/cmd/surface_tspline.rs` | `crates/engine/src/cmd/surface_tspline_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.level` | Level View | `crates/engine/src/cmd/view_navigation.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.review` | Review | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/review_pins_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.timeline` | History Timeline | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/view_home_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.edit` | Edit Welds | `crates/engine/src/cmd/weld.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.execution_class` | Execution Class | `crates/engine/src/cmd/weld.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.export` | Export Welds | `crates/engine/src/cmd/weld_export.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.import_points` | Import Weld Points | `crates/engine/src/cmd/weld_import.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.sequence` | Weld Sequence | `crates/engine/src/cmd/weld.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.size_up_to` | Size Up To | `crates/engine/src/cmd/weld.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.status` | Weld Status | `crates/engine/src/cmd/weld.rs` | `crates/engine/tests/weld_timing.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.suppress` | Suppress Weld | `crates/engine/src/cmd/weld.rs` | `crates/engine/src/cmd/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.symbol.delete` | Delete Weld Symbol | `crates/engine/src/cmd/weld.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.symbol.look` | Weld Symbol Look | `crates/engine/src/cmd/weld.rs` | `crates/ui-egui/src/joint_browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.symbol.place` | Move Weld Symbol | `crates/engine/src/cmd/weld.rs` | `crates/ui-egui/src/dialogs_weld_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.symbol.visibility` | Show or Hide Weld Symbols | `crates/engine/src/cmd/weld.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.to_bodies` | Convert Welds to Bodies | `crates/engine/src/cmd/weld.rs` | `crates/engine/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Inspect

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `inspect.accessibility` | Accessibility Analysis | `crates/engine/src/cmd/surface_analysis.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.analysis` | View Analysis | `crates/engine/src/cmd/surface_analysis.rs` | `crates/engine/tests/unit/schema/surface_analysis_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.center_of_mass` | Center of Mass | `crates/engine/src/cmd/sketch_inspect.rs` | `crates/engine/tests/unit/schema/sketch_inspect_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.classify_points` | Classify Points | `crates/engine/src/cmd/inspect.rs` | `crates/engine/src/cmd/clearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.clearance` | Clearance | `crates/engine/src/cmd/clearance.rs` | `crates/engine/tests/unit/cmd/thread_engagement_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.colored_components` | Component Colors | `crates/engine/src/cmd/inspect.rs` | `crates/engine/src/schema/inspect_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.compare` | Compare Bodies | `crates/engine/src/cmd/compare.rs` | `crates/engine/tests/unit/schema/compare_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.compare_picture` | Compare Picture | `crates/engine/src/cmd/compare_picture.rs` | `crates/engine/src/cmd/compare_picture_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.continuity` | Continuity Analysis | `crates/engine/src/cmd/surface_analysis.rs` | `crates/engine/tests/unit/schema/surface_analysis_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.curvature_comb` | Curvature Comb Analysis | `crates/engine/src/cmd/sketch_inspect.rs` | `crates/engine/tests/unit/schema/sketch_inspect_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.curvature_map` | Curvature Map Analysis | `crates/engine/src/cmd/surface_analysis.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.draft` | Draft Analysis | `crates/engine/src/cmd/surface_analysis.rs` | `crates/engine/tests/unit/schema/surface_analysis_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.environment_map` | Environment Map Analysis | `crates/engine/src/cmd/surface_analysis.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.hole_stacks` | Find Hole Stacks | `crates/engine/src/cmd/hole_stacks.rs` | `crates/engine/tests/unit/cmd/hole_stacks_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.interference` | Interference | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/cmd/thread_engagement_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.isocurve` | Isocurve Analysis | `crates/engine/src/cmd/sketch_inspect.rs` | `crates/engine/tests/unit/cmd/control_net_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.measure` | Measure | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/sheetmetal_documented_examples.rs` | same path | PRESERVED | Passed in forms_pulled_box.json |
| `inspect.minimum_radius` | Minimum Radius Analysis | `crates/engine/src/cmd/sketch_inspect.rs` | `crates/engine/tests/unit/schema/sketch_inspect_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.parameter_sweep` | Parameter Sweep | `crates/engine/src/cmd/parameter_sweep.rs` | `crates/engine/tests/unit/cmd/parameter_sweep_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.parameter_variants` | Compare Parameter Variants | `crates/engine/src/cmd/parameter_sweep.rs` | `crates/engine/tests/unit/cmd/parameter_sweep_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.section` | Section Analysis | `crates/engine/src/cmd/section.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`tool-preview.json`](../../docs/book/scripts/tool-preview.json) |
| `inspect.section.delete` | Delete Saved Section Analysis | `crates/engine/src/cmd/section.rs` | `crates/engine/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.section.list` | List Saved Section Analyses | `crates/engine/src/cmd/section.rs` | `crates/engine/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.section.rename` | Rename Saved Section Analysis | `crates/engine/src/cmd/section.rs` | `crates/engine/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.section.save` | Save Section Analysis | `crates/engine/src/cmd/section.rs` | `crates/engine/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.section.show` | Show Saved Section Analysis | `crates/engine/src/cmd/section.rs` | `crates/engine/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.silhouette` | Silhouette | `crates/engine/src/cmd/silhouette.rs` | `crates/engine/tests/unit/schema/silhouette_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.socket_reach` | Socket Reach | `crates/engine/src/cmd/socket_reach.rs` | `crates/engine/src/cmd/clearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `inspect.zebra` | Zebra Analysis | `crates/engine/src/cmd/surface_analysis.rs` | `crates/engine/tests/unit/cmd/control_net_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `canvas.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `canvas.calibrate` | Calibrate Canvas | `crates/engine/src/cmd/sketch_canvas.rs` | `crates/engine/tests/unit/schema/canvas_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `canvas.decal` | Decal | `crates/engine/src/cmd/sketch_canvas.rs` | `crates/engine/tests/unit/cmd/config_certificate_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `canvas.delete` | Delete Canvas | `crates/engine/src/cmd/sketch_canvas.rs` | `crates/engine/tests/unit/schema/canvas_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `canvas.edit` | Edit Canvas | `crates/engine/src/cmd/sketch_canvas.rs` | `crates/engine/tests/unit/cmd/sdf_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `canvas.frame_sketch` | Frame Sketch | `crates/engine/src/cmd/sketch_canvas.rs` | `crates/engine/src/cmd/component_relink_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `canvas.insert` | Canvas | `crates/engine/src/cmd/sketch_canvas.rs` | `crates/engine/tests/unit/cmd/sdf_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `canvas.straighten` | Straighten Canvas | `crates/engine/src/cmd/sketch_canvas.rs` | `crates/engine/tests/unit/schema/canvas_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `canvas.to_sketch` | Canvas to Sketch | `crates/engine/src/cmd/canvas_sketch.rs` | `crates/engine/tests/unit/schema/canvas_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `pointcloud.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `pointcloud.delete` | Delete Point Cloud | `crates/engine/src/cmd/point_cloud.rs` | `crates/engine/tests/unit/schema/point_cloud_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `pointcloud.deviation` | Point Cloud Deviation | `crates/engine/src/cmd/point_cloud_deviation.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `pointcloud.edit` | Edit Point Cloud | `crates/engine/src/cmd/point_cloud.rs` | `crates/engine/tests/unit/schema/point_cloud_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `pointcloud.insert` | Insert Point Cloud | `crates/engine/src/cmd/point_cloud.rs` | `crates/engine/tests/unit/schema/delete_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `pointcloud.list` | Point Clouds | `crates/engine/src/cmd/point_cloud.rs` | `crates/engine/tests/unit/schema/point_cloud_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `pointcloud.reload` | Reload Point Cloud | `crates/engine/src/cmd/point_cloud.rs` | `crates/engine/tests/unit/schema/point_cloud_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `scan.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `scan.align` | Align Scan | `crates/engine/src/cmd/scan_align.rs` | `crates/engine/src/cmd/scan_align_overlap_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Surfaces

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `surface.blend` | Blend Surface | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/schema/surface_blend_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.boundary` | Boundary Surface | `crates/engine/src/cmd/surface_boundary.rs` | `crates/engine/tests/unit/schema/surface_boundary_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.chamfer` | Surface Chamfer | `crates/engine/src/cmd/surface.rs` | `crates/ui-egui/src/dialogs_all_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.extend` | Extend | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/measure_surface_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.extrude` | Surface Extrude | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.fair` | Fair Surface | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/schema/surface_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.fillet` | Surface Fillet | `crates/engine/src/cmd/surface.rs` | `crates/ui-egui/src/dialogs_all_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.loft` | Surface Loft | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.match` | Match Surface | `crates/engine/src/cmd/surface_match.rs` | `crates/engine/tests/unit/schema/surface_match_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.midsurface` | Midsurface | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/schema/surface_midsurface_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.midsurface_analyze` | Midsurface Analysis | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/schema/surface_midsurface_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.morph` | Morph | `crates/engine/src/cmd/surface_morph.rs` | `crates/ui-egui/src/dialogs_assembly_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.offset` | Offset Surface | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/schema/surface_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.offset_curve` | Offset Curve | `crates/engine/src/cmd/surface_offset_curve.rs` | `crates/engine/tests/unit/cmd/surface_offset_curve_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.patch` | Patch | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/sketch3d_profiles.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.reverse_normal` | Reverse Normal | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.revolve` | Surface Revolve | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/cmd/model_axis_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.ruled` | Ruled Surface | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/schema/surface_ruled_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.stitch` | Stitch | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.sweep` | Surface Sweep | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/cmd/sweep_options_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.thicken` | Thicken | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.trim` | Trim | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/schema/surface_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.unstitch` | Unstitch | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `surface.untrim` | Untrim | `crates/engine/src/cmd/surface.rs` | `crates/engine/tests/unit/schema/surface_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Solid modelling

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `solid.align` | Align | `crates/engine/src/cmd/features_more.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.boundary_fill` | Boundary Fill | `crates/engine/src/cmd/features_more.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.bounding_solid` | Bounding Solid | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.box` | Box | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/chamfer_no_size_builds.rs` | same path | PRESERVED | Passed in chebyshev-motion-trace.json |
| `solid.cell_grid` | Cell Grid | `crates/engine/src/cmd/cell_grid.rs` | `crates/engine/tests/unit/cmd/cell_grid_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.chamfer` | Chamfer | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/chamfer_no_size_builds.rs` | same path | PRESERVED | Both builds saved and reopened [`chamfer_curved_holder_top_lip.json`](../../examples/regressions/chamfer_curved_holder_top_lip.json) |
| `solid.coil` | Coil | `crates/engine/src/cmd/features_more.rs` | `crates/engine/tests/unit/cmd/extrude_component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.combine` | Combine | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | PRESERVED | Passed in midsurface_isogrid_drafted.json |
| `solid.cone` | Cone | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/shell_regressions.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.cylinder` | Cylinder | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/shell_regressions.rs` | same path | PRESERVED | Passed in chebyshev-motion-trace.json |
| `solid.dogbone` | Dogbone | `crates/engine/src/cmd/dogbone.rs` | `crates/engine/tests/unit/cmd/dogbone_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.dome` | Dome | `crates/engine/src/cmd/features_more.rs` | `crates/engine/src/cmd/component_clone_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.draft` | Draft | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/face_name_tests.rs` | same path | PRESERVED | Passed in midsurface_stiffened_panel.json |
| `solid.emboss` | Emboss | `crates/engine/src/cmd/features_more.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.extrude` | Extrude | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/mesh_export_regressions.rs` | same path | PRESERVED | Passed in bracket.json |
| `solid.fillet` | Fillet | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/chamfer_no_size_builds.rs` | same path | PRESERVED | Passed in bracket.json |
| `solid.finger_joint` | Finger Joint | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/cmd/finger_joint_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.hole` | Hole | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | PRESERVED | Passed in drawing_m2.json |
| `solid.loft` | Loft | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/pleat_regressions.rs` | same path | PRESERVED | Passed in midsurface_stiffened_panel.json |
| `solid.mirror` | Mirror | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/step_export_regressions.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.move` | Move/Copy | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | PRESERVED | Passed in chebyshev-motion-trace.json |
| `solid.offset_face` | Offset Face | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/cmd/hole_callout_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.pattern.circular` | Circular Pattern | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`revolve.json`](../../docs/book/scripts/revolve.json) |
| `solid.pattern.path` | Pattern on Path | `crates/engine/src/cmd/features.rs` | `apps/solidcraft-cli/tests/corpus/scripts/modern-path-pattern.json` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.pattern.rectangular` | Rectangular Pattern | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | PRESERVED | Passed in sensor_enclosure.json |
| `solid.pipe` | Pipe | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/cmd/extrude_component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.press_pull` | Press Pull | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.remove` | Remove | `crates/engine/src/cmd/features_more.rs` | `crates/engine/tests/step_export_regressions.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.replace_face` | Replace Face | `crates/engine/src/cmd/features_more.rs` | `crates/engine/tests/unit/face_name_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.revolve` | Revolve | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/mesh_export_regressions.rs` | same path | PRESERVED | Both builds saved and reopened [`revolve.json`](../../docs/book/scripts/revolve.json) |
| `solid.rib` | Rib | `crates/engine/src/cmd/features_more.rs` | `crates/engine/tests/unit/cmd/lineage_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.scale` | Scale | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.shell` | Shell | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/shell_opening_regressions.rs` | same path | PRESERVED | Passed in sensor_enclosure.json |
| `solid.sphere` | Sphere | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/shell_regressions.rs` | same path | PRESERVED | Both builds saved and reopened [`fuzz_seed_141_boolean_cut.json`](../../examples/regressions/fuzz_seed_141_boolean_cut.json) |
| `solid.split_body` | Split Body | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.split_face` | Split Face | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/cmd/config_style_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.sweep` | Sweep | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/cmd/extrude_component_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`closed_sweep_torus_cut.json`](../../examples/regressions/closed_sweep_torus_cut.json) |
| `solid.tab_slot` | Tab and Slot | `crates/engine/src/cmd/tab_slot.rs` | `crates/engine/tests/unit/cmd/tab_slot_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.thread` | Thread | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/cmd/holes_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.torus` | Torus | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.transform_face` | Transform Face | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/cmd/lineage_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `solid.web` | Web | `crates/engine/src/cmd/features_more.rs` | `crates/engine/tests/unit/schema/features_more_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `face.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `face.delete` | Delete Face | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Construction geometry

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `construct.axis` | Axis | `crates/engine/src/cmd/construct_auto.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.axis.edge` | Axis Through Edge | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/cmd/gears_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.axis.normal_to_face` | Axis Perpendicular To Face or Plane | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.axis.through_cylinder` | Axis Through Cylinder/Cone/Torus | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.axis.two_planes` | Axis Through Two Planes | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/cmd/model_axis_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.axis.two_points` | Axis Through Two Points | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/cmd/model_axis_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.plane` | Plane | `crates/engine/src/cmd/construct_auto.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.plane.along_path` | Plane Along Path | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/cmd/loft_centerline_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.plane.at_angle` | Plane at Angle | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/cmd/model_axis_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.plane.axis_point` | Plane Through Axis And Point | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.plane.midplane` | Midplane | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/cmd/sketch_model_plane_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.plane.offset` | Offset Plane | `crates/engine/src/cmd/features.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.plane.perpendicular` | Perpendicular Plane | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/cmd/sketch_model_plane_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.plane.square_to_line` | Plane Through Point, Square To Line | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.plane.tangent` | Tangent Plane | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.plane.three_points` | Plane Through Three Points | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/cmd/sketch_model_plane_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.plane.two_edges` | Plane Through Two Edges | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.point` | Point | `crates/engine/src/cmd/construct_auto.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.point.along_path` | Point Along Path | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.point.average` | Point at Average of Points | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.point.center` | Point At Center Of Circle/Sphere/Torus | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.point.edge_plane` | Point At Edge And Plane | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.point.three_planes` | Point Through Three Planes | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.point.two_edges` | Point Through Two Edges | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `construct.point.vertex` | Point At Vertex | `crates/engine/src/cmd/construct.rs` | `crates/engine/tests/unit/cmd/gears_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `mesh.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `mesh.convert` | Convert Mesh | `crates/engine/src/cmd/mesh.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `mesh.reduce` | Reduce Mesh | `crates/engine/src/cmd/mesh.rs` | `crates/engine/tests/unit/schema/mesh_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `mesh.section_stack` | Section Stack | `crates/engine/src/cmd/mesh.rs` | `crates/engine/tests/unit/schema/mesh_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Files

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `file.copy` | Copy Design File | `crates/engine/src/cmd/file_library.rs` | `crates/engine/tests/unit/schema/file_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.export` | Export | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.export_3mf` | Export 3MF | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/schema/file_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.export_mjcf` | Export MJCF | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/schema/file_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.export_obj` | Export OBJ | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/schema/file_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.export_sdf` | Export SDF Model | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/cmd/sdf_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.export_step` | Export STEP | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/delete_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.export_stl` | Export STL | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/schema/file_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.export_urdf` | Export URDF | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/schema/file_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.export_urdf_options` | Export URDF with Options | `crates/engine/src/cmd/file.rs` | `crates/engine/src/cmd/urdf_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.export_view_dxf` | Export Current View as DXF | `crates/engine/src/cmd/view_dxf.rs` | `crates/engine/tests/unit/schema/silhouette_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.gerber_files` | PCB Files | `crates/engine/src/cmd/board_import.rs` | `crates/engine/src/cmd/board_import_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.gpg_keys` | Signing Keys | `crates/engine/src/cmd/file.rs` | `crates/ui-egui/tests/window_widths.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.import` | Import with Plugin | `crates/engine/src/cmd/plugin.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.import_cache_clear` | Clear Reused Imports | `crates/engine/src/cmd/file.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.insert_gerber` | Insert PCB | `crates/engine/src/cmd/board_import.rs` | `crates/engine/tests/unit/schema/board_import_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.insert_mesh` | Insert Mesh | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/cmd/hole_stacks_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.insert_step` | Insert STEP | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/cmd/dogbone_tests.rs` | same path | PRESERVED | Both readers recognized original STEP and IGES exports as Z-up in both builds. FORMA also recognized its own exports. [Details](BACKWARD-COMPATIBILITY.md#step-and-iges-orientation) |
| `file.move` | Move Design File | `crates/engine/src/cmd/file_library.rs` | `crates/engine/tests/unit/schema/file_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.new` | New Design | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/cmd/stable_profiles_sides_tests.rs` | same path | PRESERVED | Passed in chebyshev-motion-trace.json |
| `file.open_in_easyprint` | Open with EasyPrint | `crates/engine/src/cmd/file.rs` | `crates/engine/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.revert_saved` | Revert to Saved | `crates/engine/src/cmd/file.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.save` | Save | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/cmd/config_style_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.save_as` | Save As | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/save_as_cache.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.save_mesh` | Save As Mesh | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/schema/insert_mesh_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.send_to_slicer` | Send to Slicer | `crates/engine/src/cmd/file.rs` | `crates/engine/src/tests/mesh_convert.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.slicers` | Installed Slicers | `crates/engine/src/cmd/file.rs` | `crates/engine/src/schema/slicers_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.stl_to_step` | Convert STL to STEP | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/schema/insert_mesh_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.trash` | Move Design File to Trash | `crates/engine/src/cmd/file_library.rs` | `crates/engine/tests/unit/schema/file_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `file.verify` | Verify Signature | `crates/engine/src/cmd/file.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `model.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `model.body_features` | List Body Features | `crates/engine/src/cmd/inspect.rs` | `apps/solidcraft-cli/tests/run_results.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `model.edges` | List Edges | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/sketch_ids_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `model.faces` | List Faces | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/config_certificate_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `model.mesh` | Read Body Mesh | `crates/engine/src/cmd/plugin.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `model.threads` | List Threads | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/thread_engagement_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `plugin.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `plugin.check` | Check Plugin | `crates/engine/src/cmd/plugin.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.edit` | Edit Plugin Operation | `crates/engine/src/cmd/plugin.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.grants` | Plugin Approvals | `crates/engine/src/cmd/plugin.rs` | `apps/solidcraft-cli/tests/run_results.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.inspect` | Inspect Plugin | `crates/engine/src/cmd/plugin.rs` | `apps/solidcraft-cli/tests/run_results.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.install` | Install Plugin | `crates/engine/src/cmd/plugin.rs` | `apps/solidcraft-cli/tests/run_results.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.list` | List Plugins | `crates/engine/src/cmd/plugin.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.precompile` | Precompile Plugin | `crates/engine/src/cmd/plugin.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.preview` | Plugin Preview | `crates/engine/src/cmd/plugin.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.remove` | Remove Plugin | `crates/engine/src/cmd/plugin.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.revoke` | Revoke Plugin Approvals | `crates/engine/src/cmd/plugin.rs` | `apps/solidcraft-cli/tests/run_results.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.run` | Run Plugin | `crates/engine/src/cmd/plugin.rs` | `apps/solidcraft-cli/tests/run_results.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plugin.tools` | List Plugin Tools | `crates/engine/src/cmd/plugin.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `storage.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `storage.delete_blob` | Delete Plugin File | `crates/engine/src/cmd/plugin_storage.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `storage.get` | Read Plugin Data | `crates/engine/src/cmd/plugin_storage.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `storage.list` | List Plugin Data | `crates/engine/src/cmd/plugin_storage.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `storage.patch` | Patch Plugin Data | `crates/engine/src/cmd/plugin_storage.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `storage.set` | Set Plugin Data | `crates/engine/src/cmd/plugin_storage.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Sheet metal

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `sheet.bead` | Bead | `crates/engine/src/cmd/sheet.rs` | `crates/engine/src/cmd/sheet_surface_bead_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.convert` | Convert to Sheet Metal | `crates/engine/src/cmd/sheet.rs` | `crates/engine/tests/unit/cmd/sheet_parity_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.corner_join` | Corner Join | `crates/engine/src/cmd/sheet.rs` | `crates/engine/src/cmd/sheet_surface_convert_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.export_bend_table` | Export Bend Table | `crates/engine/src/cmd/sheet.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.export_dxf` | Export Flat Pattern as DXF | `crates/engine/src/cmd/sheet.rs` | `crates/engine/tests/unit/cmd/sheet_surface_tab_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.flange` | Flange | `crates/engine/src/cmd/sheet.rs` | `crates/engine/tests/sheetmetal_documented_examples.rs` | same path | PRESERVED | Both builds saved and reopened [`hem.json`](../../docs/book/scripts/hem.json) |
| `sheet.flat_pattern` | Create Flat Pattern | `crates/engine/src/cmd/sheet.rs` | `crates/engine/tests/unit/cmd/sheet_batch_cuts_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.fold` | Fold | `crates/engine/src/cmd/sheet.rs` | `crates/engine/tests/unit/cmd/sheet_face_names_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.hardware` | Press-in Hardware | `crates/engine/src/cmd/sheet.rs` | `crates/engine/src/cmd/drawing_hardware_callout_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.hem` | Hem | `crates/engine/src/cmd/sheet.rs` | `crates/engine/src/cmd/sheet_surface_convert_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`hem.json`](../../docs/book/scripts/hem.json) |
| `sheet.manage_rules` | Sheet Metal Rules | `crates/engine/src/cmd/sheet.rs` | `crates/engine/tests/sheetmetal_documented_examples.rs` | same path | PRESERVED | Both builds saved and reopened [`hem.json`](../../docs/book/scripts/hem.json) |
| `sheet.measure_body` | Measure Sheet Metal Body | `crates/engine/src/cmd/sheet.rs` | `crates/engine/src/cmd/sheet_convert_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.path_flange` | Path Flange | `crates/engine/src/cmd/sheet.rs` | `crates/engine/src/cmd/sheet_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.perforate` | Perforate | `crates/engine/src/cmd/sheet.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.recognize` | Recognize Sheet Metal | `crates/engine/src/cmd/sheet.rs` | `crates/engine/tests/unit/loft_sheet_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.refold` | Refold | `crates/engine/src/cmd/sheet.rs` | `crates/engine/tests/unit/cmd/sheet_face_names_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.rule_library` | Sheet Metal Standard Library | `crates/engine/src/cmd/sheet.rs` | `crates/engine/src/cmd/sheet_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.rules` | List Sheet Metal Rules | `crates/engine/src/cmd/sheet.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.tab` | Tab | `crates/engine/src/cmd/sheet.rs` | `crates/engine/tests/unit/cmd/offset_plane_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `sheet.unfold` | Unfold | `crates/engine/src/cmd/sheet.rs` | `crates/engine/tests/unit/cmd/sheet_face_names_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Plastic parts

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `plastic.assign_rule` | Assign Plastic Rule | `crates/engine/src/cmd/plastic.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plastic.boss` | Boss | `crates/engine/src/cmd/plastic.rs` | `crates/engine/tests/unit/cmd/lineage_face_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`enclosure.json`](../../docs/book/scripts/enclosure.json) |
| `plastic.lip` | Lip | `crates/engine/src/cmd/plastic.rs` | `crates/engine/tests/unit/schema/plastic_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`lip-result.json`](../../docs/book/scripts/lip-result.json) |
| `plastic.manage_rules` | Manage Plastic Rules | `crates/engine/src/cmd/plastic.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plastic.rest` | Rest | `crates/engine/src/cmd/plastic.rs` | `crates/engine/tests/unit/schema/plastic_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plastic.rules` | List Plastic Rules | `crates/engine/src/cmd/plastic.rs` | `crates/engine/tests/unit/schema/plastic_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `plastic.snap_fit` | Snap Fit | `crates/engine/src/cmd/plastic.rs` | `crates/engine/tests/unit/schema/plastic_tests.rs` | same path | PRESERVED | Passed in sensor_enclosure.json |

## `frame.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `frame.cope` | Cope Round Tube | `crates/engine/src/cmd/frame.rs` | `crates/engine/src/cmd/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.end_cap` | End Cap | `crates/engine/src/cmd/frame_end_cap.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.export_cope_dxf` | Export Cope Template as DXF | `crates/engine/src/cmd/frame.rs` | `crates/engine/tests/unit/schema/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.gusset` | Gusset | `crates/engine/src/cmd/frame_gusset.rs` | `crates/engine/src/cmd/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.member` | Frame Member | `crates/engine/src/cmd/frame.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.multi_trim` | Multi-Trim Corner | `crates/engine/src/cmd/frame.rs` | `crates/engine/tests/unit/schema/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.plate` | Mounting Plate | `crates/engine/src/cmd/frame.rs` | `crates/engine/tests/unit/schema/frame_plate_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.profile.insert` | Insert Profile | `crates/engine/src/cmd/frame.rs` | `crates/engine/tests/unit/schema/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.profile.list` | Profile Library | `crates/engine/src/cmd/frame.rs` | `crates/engine/tests/unit/schema/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.profile.properties` | Profile Properties | `crates/engine/src/cmd/frame.rs` | `crates/engine/tests/unit/schema/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.remove_member` | Remove Tube | `crates/engine/src/cmd/frame.rs` | `crates/engine/tests/unit/schema/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.rotate_member` | Rotate Member | `crates/engine/src/cmd/frame_rotate_member.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `frame.trim` | Trim/Extend | `crates/engine/src/cmd/frame.rs` | `crates/engine/tests/unit/schema/frame_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `form.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `form.blend.export` | Export Blender Forms | `crates/engine/src/cmd/forms_prototype.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.blend.import` | Import Blender Forms | `crates/engine/src/cmd/forms_prototype.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.edit` | Edit Form | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/tests/unit/cmd/extrude_component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.pipe` | Form Pipe | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.close` | Cancel Form | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/edit_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.commit` | Finish Form | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/tests/unit/cmd/extrude_component_tests.rs` | same path | PRESERVED | Passed in forms_pulled_box.json |
| `form.prototype.create` | Create Form | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/tests/unit/cmd/extrude_component_tests.rs` | same path | PRESERVED | Passed in forms_pulled_box.json |
| `form.prototype.extrude_drag` | Extrude Form by Dragging | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.finish_options` | Form Finish Options | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/tests/unit/cmd/extrude_component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.insert_edge` | Insert Form Edge | `crates/engine/src/cmd/forms_prototype.rs` | `crates/ui-egui/src/environment_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.insert_loop` | Insert Form Edge Loop | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.insert_points` | Insert Form Points | `crates/engine/src/cmd/forms_prototype.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.inspect` | Inspect Form | `crates/engine/src/cmd/forms_prototype.rs` | `apps/solidcraft-cli/tests/run_results.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.match` | Match Form Boundary | `crates/engine/src/cmd/forms_prototype.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.parameters` | Form Parameters | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.project` | Straighten or Flatten Form | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.quality` | Form Preview Quality | `crates/engine/src/cmd/forms_prototype.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.redo` | Redo Form Edit | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/edit_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.refine` | Refine Form Faces | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.set_surface_vertices` | Pull Form Surface | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.set_vertices` | Pull Form Vertices | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/edit_face_tests.rs` | same path | PRESERVED | Passed in forms_pulled_box.json |
| `form.prototype.symmetry` | Form Symmetry | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.tool.apply` | Apply Form Tool | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/crash_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.tool.begin` | Preview Form Tool | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/edit_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.tool.cancel` | Cancel Form Tool | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/edit_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.tool.preview` | Update Form Tool Preview | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/edit_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.topology` | Edit Form Topology | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/edit_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.transform` | Place Form | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.undo` | Undo Form Edit | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/edit_face_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.unweld` | Unweld Form | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.validate` | Check Form CAD | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/schema/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.prototype.weld` | Weld Forms | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.refined_weld` | Weld Refined Forms | `crates/engine/src/cmd/forms_prototype.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.refined_weld.remove` | Remove Refined Form Weld | `crates/engine/src/cmd/forms_prototype.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.repair` | Repair Form Support | `crates/engine/src/cmd/forms_prototype.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `form.surface` | Form Surface | `crates/engine/src/cmd/forms_prototype.rs` | `crates/engine/src/cmd/forms_prototype/freeze_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `weld.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `weld.create` | Weld | `crates/engine/src/cmd/weld.rs` | `crates/engine/tests/weld_timing.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `weld.delete` | Delete Weld | `crates/engine/src/cmd/weld.rs` | `crates/engine/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Components

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `component.activate` | Activate Component | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | PRESERVED | Passed in chebyshev-motion-trace.json |
| `component.activate.parent` | Activate Parent | `crates/engine/src/cmd/component.rs` | `crates/engine/src/cmd/motion_sweep_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.break_link` | Break Link | `crates/engine/src/cmd/component_link.rs` | `crates/engine/src/cmd/component_link_tree_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.capture_position` | Capture Position | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.copies` | Find Identical Copies | `crates/engine/src/cmd/component_link.rs` | `crates/engine/src/cmd/component_link_tree_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.copy_bodies` | Paste Bodies | `crates/engine/src/cmd/component.rs` | `crates/engine/src/cmd/occurrence_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.create` | New Component | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/save_as_cache.rs` | same path | PRESERVED | Passed in chebyshev-motion-trace.json |
| `component.cycle_color` | Cycle Component Color | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/schema/component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.delete` | Delete Component | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.edit_in_place` | Edit in Place | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/schema/component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.extract` | Extract to File | `crates/engine/src/cmd/component_link.rs` | `crates/engine/src/cmd/component_link_tree_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.finish_edit` | Finish Edit | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/schema/component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.from_bodies` | Create Components from Bodies | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.hide_history` | Hide Component History | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_history_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.insert_design` | Insert Design | `crates/engine/src/cmd/component_link.rs` | `crates/engine/tests/unit/cmd/component_link_saved_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.links` | List Links | `crates/engine/src/cmd/component_link.rs` | `crates/engine/tests/unit/cmd/generator_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.list` | List Components | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/generator_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.metadata` | Part Properties | `crates/engine/src/cmd/bom.rs` | `crates/engine/tests/unit/schema/bom_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.metadata.set` | Change Part Properties | `crates/engine/src/cmd/bom.rs` | `crates/engine/tests/unit/cmd/generator_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.move_bodies` | Move Bodies to Component | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.move_features` | Move Features to Component | `crates/engine/src/cmd/component.rs` | `crates/engine/src/cmd/component_transfer_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.move_sketches` | Move Sketches to Component | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/schema/component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.move_sketches.to_parts` | Move Sketches to Their Parts | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/schema/component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.paste_from_design` | Paste from Another Design | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.paste_new` | Paste New | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.physical_override` | Mass Override | `crates/engine/src/cmd/component.rs` | `crates/engine/src/cmd/component_relink_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.properties` | Component Physical Properties | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.relink` | Relink Source | `crates/engine/src/cmd/component_link.rs` | `crates/engine/src/cmd/component_link_tree_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.rename` | Rename Component | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/config_style_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.replace_with_link` | Replace with Link | `crates/engine/src/cmd/component_link.rs` | `crates/engine/src/cmd/component_link_tree_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.revert_position` | Revert Position | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/schema/component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.show_history` | Show Component History | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_history_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.unlock` | Unlock Contents | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/schema/component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `component.update_links` | Update Links | `crates/engine/src/cmd/component_link.rs` | `crates/engine/tests/unit/cmd/generator_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `body.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `body.collision` | Collision Shape | `crates/engine/src/cmd/component.rs` | `crates/engine/src/cmd/component_relink_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `body.edge_lines` | Edge Lines | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `body.print_face` | Print Face | `crates/engine/src/cmd/print_face.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `body.print_faces` | Check Print Faces | `crates/engine/src/cmd/print_face.rs` | `crates/engine/src/cmd/features_more_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `body.remove_history` | Remove History | `crates/engine/src/cmd/remove_history.rs` | `crates/engine/tests/unit/sketch_edit_removed_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `body.rename` | Rename Body | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/cmd/config_style_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`front_triangle_hull_triangle.json`](../../examples/regressions/front_triangle_hull_triangle.json) |
| `body.repair` | Repair Part | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `occurrence.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `occurrence.align` | Align Occurrence | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/schema/component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `occurrence.bom_type` | Bill of Materials Type | `crates/engine/src/cmd/bom.rs` | `crates/engine/tests/unit/schema/bom_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `occurrence.copy` | Paste (Instance) | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `occurrence.drag` | Drag Occurrence | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `occurrence.ground` | Ground | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | PRESERVED | Passed in chebyshev-motion-trace.json |
| `occurrence.move` | Move Occurrence | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `occurrence.properties` | Occurrence Physical Properties | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/schema/component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `occurrence.reparent` | Move to Component | `crates/engine/src/cmd/component.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `browser.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `browser.collapse_all` | Collapse All | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.expand_all` | Expand All | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.find` | Search the Browser | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.group` | New Group | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.isolate` | Isolate | `crates/engine/src/cmd/browser.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.move` | Move Browser Items | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.opacity` | Opacity | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.order` | Order Browser Items | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.rename_group` | Rename Group | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.reparent` | Move to Component | `crates/engine/src/cmd/component.rs` | `crates/engine/src/cmd/component_transfer_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.toggle_planes` | Show/Hide Planes | `crates/engine/src/cmd/browser.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.toggle_reference` | Show/Hide Reference Geometry | `crates/engine/src/cmd/browser.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.ungroup` | Ungroup | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.unisolate` | Exit Isolation | `crates/engine/src/cmd/browser.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `browser.visibility` | Show/Hide | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/cmd/control_net_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Assembly joints

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `joint.as_built` | As-Built Joint | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.cam` | Cam | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/schema/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.create` | Joint | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/cmd/assembly_stability_tests.rs` | same path | PRESERVED | Passed in chebyshev-motion-trace.json |
| `joint.delete` | Delete Joint | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/schema/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.drive` | Drive Joints | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.dynamics` | Joint Dynamics | `crates/engine/src/cmd/joints.rs` | `crates/engine/src/cmd/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.edit` | Edit Joint | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.find_limits` | Find Joint Limits | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/contact_sweep_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.gear` | Gear | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/cmd/gears_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.inspect` | Inspect Joint | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/schema/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.limits` | Joint Limits | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/schema/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.list` | List Joints | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/cmd/gears_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.motion_link` | Motion Link | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/schema/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.origin` | Joint Origin | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/cmd/extrude_component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.origin_frame` | Export Origin as Frame | `crates/engine/src/cmd/joints.rs` | `crates/engine/src/cmd/urdf_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.rack_pinion` | Rack and Pinion | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/schema/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.reach` | Reach Point | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.rigid_group` | Rigid Group | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/schema/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.screw` | Screw | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/schema/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.solve` | Solve Joints | `crates/engine/src/cmd/joints.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `joint.sweep` | Sweep Joint | `crates/engine/src/cmd/motion.rs` | `crates/engine/tests/unit/schema/joint_sweep_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `assembly.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `assembly.bom` | Bill of Materials | `crates/engine/src/cmd/bom.rs` | `crates/engine/tests/unit/schema/bom_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assembly.bom.item.set` | Change Item Number | `crates/engine/src/cmd/bom.rs` | `crates/engine/src/cmd/bom_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assembly.bom.renumber` | Renumber Items | `crates/engine/src/cmd/bom.rs` | `crates/engine/src/cmd/bom_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assembly.constraint.create` | Constrain | `crates/engine/src/cmd/assembly_constraint.rs` | `crates/engine/tests/unit/schema/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assembly.constraint.edit` | Edit Constraint | `crates/engine/src/cmd/assembly_constraint.rs` | `crates/engine/tests/unit/schema/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `assembly.mass_properties` | Mass Properties | `crates/engine/src/cmd/mass_properties.rs` | `crates/engine/tests/unit/schema/mass_properties_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `contact.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `contact.check` | Check Contact | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/contact_sweep_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `contact.create` | New Contact Set | `crates/engine/src/cmd/motion.rs` | `crates/engine/tests/unit/schema/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `contact.disable_all` | Disable Contact | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/contact_sweep_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `contact.edit` | Edit Contact Set | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/motion_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `contact.enable_all` | Enable All Contact | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/motion_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `contact.enable_sets` | Enable Contact Sets | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/contact_sweep_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `contact.list` | List Contact Sets | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `motion.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `motion.delete` | Delete Motion Study | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/drawing_view_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `motion.export` | Export Motion Study | `crates/engine/src/cmd/motion.rs` | `crates/engine/tests/unit/schema/motion_play_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `motion.export_animation` | Export Motion Animation | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/motion_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `motion.interference` | Motion Interference | `crates/engine/src/cmd/motion.rs` | `crates/engine/tests/unit/schema/motion_analysis_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `motion.list` | List Motion Studies | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/joints_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `motion.play` | Play Motion Study | `crates/engine/src/cmd/motion.rs` | `crates/engine/tests/unit/schema/motion_play_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `motion.plot` | Plot Motion Study | `crates/engine/src/cmd/motion.rs` | `crates/engine/tests/unit/schema/motion_analysis_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `motion.simulate` | Simulate Motion | `crates/engine/src/cmd/motion_simulate.rs` | `crates/engine/src/cmd/motion_analysis_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `motion.study` | Motion Study | `crates/engine/src/cmd/motion.rs` | `crates/engine/tests/unit/cmd/assembly_stability_tests.rs` | same path | PRESERVED | Passed in chebyshev-motion-trace.json |
| `motion.trace` | Motion Trace | `crates/engine/src/cmd/motion.rs` | `crates/engine/tests/unit/schema/motion_trace_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `motion.trace.edit` | Edit Motion Trace | `crates/engine/src/cmd/motion.rs` | `crates/engine/tests/unit/schema/motion_trace_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `motion.trace.keep` | Keep Motion Trace | `crates/engine/src/cmd/motion.rs` | `crates/engine/tests/unit/schema/motion_trace_tests.rs` | same path | PRESERVED | Passed in chebyshev-motion-trace.json |

## `explode.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `explode.create` | Exploded View | `crates/engine/src/cmd/motion.rs` | `crates/engine/tests/unit/schema/component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `explode.delete` | Delete Exploded View | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/drawing_view_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `explode.list` | List Exploded Views | `crates/engine/src/cmd/motion.rs` | `crates/engine/src/cmd/motion_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `explode.show` | Show Exploded View | `crates/engine/src/cmd/motion.rs` | `crates/engine/tests/unit/schema/component_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `layout.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `layout.apply` | Apply Layout | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `layout.delete` | Delete Layout | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `layout.get` | Inspect Layout | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `layout.reset` | Reset Layout | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `layout.save` | Save Layout | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `layout.workspace.select` | Select Layout Workspace | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `panel.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `panel.action` | Run Panel Header Action | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.activate` | Activate Panel Tab | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.close` | Close Panel | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.collapse` | Collapse Panel Section | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.dismiss` | Dismiss Panel Peek | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.float` | Float Panel | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.focus` | Focus Panel | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.focus.next` | Focus Next Panel | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.focus.previous` | Focus Previous Panel | `crates/engine/src/cmd/panels.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.list` | List Panels | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.move` | Move Panel | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.move.next_zone` | Move Panel to Next Zone | `crates/engine/src/cmd/panels.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.native_close` | Redock Native Panel Section | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.open` | Open Panel | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.peek` | Peek Collapsed Panel | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.popout` | Pop Out Panel | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.reset_pair` | Reset Panel Sash | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.resize` | Resize Panel Section | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.resize_pair` | Resize Panel Sash | `crates/engine/src/cmd/panels.rs` | `crates/engine/tests/unit/panels/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.sash.down` | Resize Panel Sash Down | `crates/engine/src/cmd/panels.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.sash.left` | Resize Panel Sash Left | `crates/engine/src/cmd/panels.rs` | `crates/ui-egui/src/settings_profiles_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.sash.reset` | Reset Focused Panel Sash | `crates/engine/src/cmd/panels.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.sash.right` | Resize Panel Sash Right | `crates/engine/src/cmd/panels.rs` | `crates/ui-egui/src/settings_profiles_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.sash.up` | Resize Panel Sash Up | `crates/engine/src/cmd/panels.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `panel.toggle` | Toggle Focused Panel | `crates/engine/src/cmd/panels.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Configurations

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `config.activate` | Activate Configuration | `crates/engine/src/cmd/config.rs` | `crates/engine/tests/unit/cmd/config_certificate_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `config.column` | Configuration Column | `crates/engine/src/cmd/config.rs` | `crates/engine/tests/unit/cmd/config_style_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `config.configure` | Configure | `crates/engine/src/cmd/config.rs` | `crates/engine/tests/unit/cmd/config_certificate_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `config.preview` | Preview Configuration | `crates/engine/src/cmd/config.rs` | `crates/engine/tests/unit/cmd/config_certificate_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `config.row` | Configuration Row | `crates/engine/src/cmd/config.rs` | `crates/engine/tests/unit/cmd/config_certificate_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `config.rule` | Configuration Rule | `crates/engine/src/cmd/config.rs` | `crates/engine/tests/unit/cmd/config_style_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `config.rules` | Configuration Rules | `crates/engine/src/cmd/config.rs` | `crates/engine/tests/unit/schema/config_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `config.table` | Display Configuration Table | `crates/engine/src/cmd/config.rs` | `crates/engine/tests/unit/cmd/config_style_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `config.update_from_design` | Update Configuration from Design | `crates/engine/src/cmd/config.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `parts.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `parts.fastener` | Insert Fastener | `crates/engine/src/cmd/parts.rs` | `crates/engine/tests/unit/cmd/fastener_rationalize_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parts.insert` | Insert Part | `crates/engine/src/cmd/parts.rs` | `crates/engine/tests/unit/cmd/config_style_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parts.library` | Standard Parts | `crates/engine/src/cmd/parts.rs` | `crates/engine/tests/unit/cmd/parts_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parts.resize` | Change Part Size | `crates/engine/src/cmd/parts.rs` | `crates/engine/tests/unit/cmd/config_style_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parts.seats` | Resolve Fastener Seats | `crates/engine/src/cmd/parts.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `pulley.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `pulley.insert` | Insert Pulley | `crates/engine/src/cmd/pulleys.rs` | `crates/engine/src/cmd/pulleys_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `shaft_spline.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `shaft_spline.insert` | Shaft Spline | `crates/engine/src/cmd/shaft_spline.rs` | `crates/engine/tests/unit/schema/shaft_spline_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `document.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `document.activate` | Show Design | `crates/engine/src/cmd/documents.rs` | `crates/mcp/src/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `document.close` | Close design | `crates/engine/src/cmd/documents.rs` | `crates/engine/src/cmd/save_refresh_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `document.inspect` | Inspect Design | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/parameter_sweep_tests.rs` | same path | PRESERVED | Passed in MCP review read |
| `document.list` | List Designs | `crates/engine/src/cmd/documents.rs` | `crates/control/src/client_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `document.metadata` | Design Properties | `crates/engine/src/cmd/metadata.rs` | `crates/engine/tests/unit/schema/metadata_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `document.metadata.remove` | Remove Design Property | `crates/engine/src/cmd/metadata.rs` | `crates/engine/tests/unit/schema/metadata_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `document.metadata.set` | Change Design Properties | `crates/engine/src/cmd/metadata.rs` | `crates/engine/tests/unit/schema/metadata_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `document.revision` | Design Revision | `crates/engine/src/cmd/inspect.rs` | `crates/control/src/client_tests.rs` | same path | PRESERVED | Passed in MCP review read |
| `document.units` | Change Design Units | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/cmd/cell_grid_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `view.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `view.ambient_occlusion` | Ambient Occlusion | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.angle_readout` | View Angles | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.apply` | Restore Named View | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`equation-circle.json`](../../docs/book/scripts/equation-circle.json) |
| `view.back` | Back View | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.bottom` | Bottom View | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.browser` | Browser Tree | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/view_home_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.delete` | Delete Named View | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.fit` | Fit | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.frame` | Set View Orientation | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.front` | Front View | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.graphics_preset` | Graphics Preset | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.grid` | Grid | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.ground_shadow` | Ground Shadow | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.history_layout` | History layout | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.home` | Home View | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.isolate_others` | Show Isolated-Away Parts | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/viewport_overlays_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.isometric` | Isometric View | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.layout` | Workspace layout | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.left` | Left View | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.list` | List Named Views | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.navigate` | Navigate View | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.navigation_bar` | Navigation Bar | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.navigator` | Custom View Navigator | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.next_tab` | Next Tab | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.normal_to` | Normal to Selection | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.orbit_mode` | Orbit Mode | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/nav_mode_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.origin_axes_across_view` | Origin Axes Across the Whole View | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.pan_mode` | Pan Mode | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/nav_mode_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.parts_library` | Parts library | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/panel_runtime/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.perspective` | Perspective view | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.pick` | Pick by Ray | `crates/engine/src/cmd/view_pick.rs` | `crates/engine/tests/unit/schema/view_pick_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.plane_size` | Resize Plane | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/construct_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.previous_tab` | Previous Tab | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.rename` | Rename Named View | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.render_browser` | Render Browser | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/render_workspace_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.render_dock` | Move Render Dock | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/render_workspace_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.render_focus` | Render Focus View | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/render_workspace_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.render_frame` | Render Frame Guides | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/render_workspace_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.render_inspector` | Render Inspector | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.render_live` | Pause or Resume Live Render | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/render_workspace_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.render_select` | Render selection | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/render_workspace_inspector_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.render_stage` | Render Stage | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.reset_home` | Reset Home View | `crates/engine/src/cmd/browser.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.ribbon_tabs_only` | Ribbon Tabs Only | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.right` | Right View | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.save` | New Named View | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.scale_bar` | Scale Bar | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.set_compass` | Set View Compass | `crates/engine/src/cmd/tab_views.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.set_home` | Set Current View as Home | `crates/engine/src/cmd/browser.rs` | `crates/engine/tests/unit/schema/browser_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.shots_strip` | Shots Strip | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.spin` | Continuous Orbit | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.status_details` | Viewport Status Details | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.status_items` | Viewport Status Items | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.tool` | Navigation Tool | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.tool.zoom` | Drag to Zoom | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/view_home_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.toolbar_reset_all` | Reset All Toolbar Tabs | `crates/engine/src/cmd/view_navigation.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.top` | Top View | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.visual_style` | Visual Style | `crates/engine/src/cmd/view_navigation.rs` | `crates/engine/tests/unit/schema/view_navigation_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `view.zoom_mode` | Zoom Mode | `crates/engine/src/cmd/view_navigation.rs` | `crates/ui-egui/src/nav_mode_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `note.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `note.add` | Add Note | `crates/engine/src/cmd/notes.rs` | `crates/engine/tests/unit/cmd/hole_callout_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `note.delete` | Delete Note | `crates/engine/src/cmd/notes.rs` | `crates/engine/tests/unit/cmd/notes_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `note.list` | List Notes | `crates/engine/src/cmd/notes.rs` | `crates/engine/tests/unit/cmd/notes_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `note.update` | Edit Note | `crates/engine/src/cmd/notes.rs` | `crates/engine/tests/unit/cmd/notes_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `selection.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `selection.delete` | Delete | `crates/engine/src/cmd/delete.rs` | `crates/engine/tests/unit/cmd/named_selection_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `selection.get` | Get Selection | `crates/engine/src/cmd/selection.rs` | `crates/engine/tests/unit/schema/selection_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `ui.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `ui.appBarCustomize` | Customize App Bar... | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `ui.appBarReset` | Reset App Bar | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `ui.assistant` | Toggle Assistant | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `ui.dialog_ok` | Dialog OK | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `ui.palette` | Search Commands | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `ui.toggle_visibility` | Show/Hide Selection | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Edit

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `edit.checkpoint` | Checkpoint | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `edit.redo` | Redo | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/atomic_commands.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `edit.repeat` | Repeat Last Command | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `edit.restore_checkpoint` | Restore Checkpoint | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `edit.undo` | Undo | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/atomic_commands.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Timeline

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `timeline.add` | Add Recorded Feature | `crates/engine/src/cmd/script.rs` | `crates/engine/tests/shell_regressions.rs` | same path | PRESERVED | Both builds saved and reopened [`battery_case_pleats.json`](../../examples/regressions/battery_case_pleats.json) |
| `timeline.compute_all` | Compute All | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/cmd/revolve_convention_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.copy` | Copy Features | `crates/engine/src/cmd/clipboard.rs` | `crates/engine/tests/unit/cmd/offset_identity_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.delete` | Delete | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/shell_regressions.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.dependents` | Feature Dependents | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.edit` | Edit Feature | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.export_script` | Export Command Script | `crates/engine/src/cmd/script.rs` | `crates/engine/tests/unit/schema/timeline_clipboard_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.group` | New Feature Folder | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/cmd/config_style_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.inspect` | Inspect Feature | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/cmd/cell_grid_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.move_many` | Move Timeline Items | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.move_to_group` | Move Features to Folder | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.paste` | Paste Features | `crates/engine/src/cmd/clipboard.rs` | `crates/engine/tests/unit/cmd/offset_identity_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.play` | Play History | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.redefine` | Edit Feature | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`closed_sweep_torus_cut.json`](../../examples/regressions/closed_sweep_torus_cut.json) |
| `timeline.rename` | Rename | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/cmd/revolve_convention_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.rename_group` | Rename Feature Folder | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.reorder` | Reorder Feature | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/cmd/hole_callout_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.reorder_many` | Reorder Features | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.roll_to` | Roll History Marker | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.roll_to_end` | Roll History to End | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.roll_to_start` | Roll History to Start | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.rollback` | Move Timeline Marker | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/cmd/extrude_component_tests.rs` | same path | PRESERVED | Both builds saved and reopened [`shallow_cuts_after_earlier_pocket.json`](../../examples/regressions/shallow_cuts_after_earlier_pocket.json) |
| `timeline.step_back` | Step History Back | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.step_forward` | Step History Forward | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.suppress` | Suppress Feature | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/pleat_regressions.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `timeline.ungroup` | Remove Feature Folders | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `select.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `select.all` | Select All | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/drawing_image_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `select.boundary` | Select Boundary | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `select.clear` | Clear Selection | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/cmd/named_selection_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `select.edge_loop` | Select Edge Loop | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `select.filter` | Selection filter | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/schema/select_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `select.invert` | Invert Selection | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `select.mode` | Selection Mode | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `select.same_look` | Select Same Look | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/schema/select_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `select.set` | Select | `crates/engine/src/cmd/edit.rs` | `crates/engine/tests/unit/cmd/named_selection_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `select.sharp_edges` | Select Sharp Edges | `crates/engine/src/cmd/edit.rs` | `crates/engine/src/cmd/edit_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `parameters.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `parameters.add` | Add User Parameter | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/boolean_regression_tests.rs` | same path | PRESERVED | Passed in chebyshev-motion-trace.json |
| `parameters.change` | Change Parameters | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/pleat_regressions.rs` | same path | PRESERVED | Passed in bracket.json |
| `parameters.comment` | Comment Parameter | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/schema/parameters_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.complete` | Complete Expression | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/schema/parameters_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.delete` | Delete Parameter | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/cmd/sketch_text_expr_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.export` | Export Parameters | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/schema/parameters_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.favorite` | Favorite Parameter | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/schema/parameters_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.graph` | Parameter Graph | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/cmd/sketch_text_expr_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.import` | Import Parameters | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/schema/parameters_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.list` | List Parameters | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/cmd/sketch_text_expr_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.move` | Move Parameter | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/schema/parameters_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.rename` | Rename Parameter | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/cmd/sketch_point_expr_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `parameters.users` | Parameter Users | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/cmd/sketch_point_expr_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `expr.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `expr.evaluate` | Evaluate Expression | `crates/engine/src/cmd/parameters.rs` | `crates/engine/tests/unit/cmd/tab_slot_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## Documents

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `doc.info` | Design File Info | `crates/engine/src/cmd/inspect.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `doc.open` | Open | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/draft_regressions.rs` | same path | PRESERVED | Both readers recognized original STEP and IGES exports as Z-up in both builds. FORMA also recognized its own exports. [Details](BACKWARD-COMPATIBILITY.md#step-and-iges-orientation) |
| `doc.recover` | Recover Design | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/schema/file_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `doc.recovery_discard` | Discard Recovered Design | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/schema/file_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `doc.recovery_list` | Recoverable Designs | `crates/engine/src/cmd/file.rs` | `crates/engine/tests/unit/schema/file_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `material.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `material.assign` | Physical Material | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `material.create` | New Physical Material | `crates/engine/src/cmd/materials.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `material.delete` | Delete Physical Material | `crates/engine/src/cmd/materials.rs` | `crates/engine/tests/unit/schema/materials_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `material.edit` | Edit Physical Material | `crates/engine/src/cmd/materials.rs` | `crates/engine/tests/unit/cmd/material_card_persistence_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `material.inspect` | Inspect Physical Material | `crates/engine/src/cmd/materials.rs` | `crates/engine/tests/unit/cmd/material_card_persistence_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `material.list` | List Materials | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/material_card_persistence_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `material.properties.directional` | Directional Elastic Modulus | `crates/engine/src/cmd/material_properties.rs` | `crates/engine/tests/unit/schema/material_properties_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `material.properties.validate` | Validate Physical Material Data | `crates/engine/src/cmd/material_properties.rs` | `crates/engine/tests/unit/schema/material_properties_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `appearance.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `appearance.assign` | Appearance | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/component_foreign_tests.rs` | same path | PRESERVED | Passed in chebyshev-motion-trace.json |
| `appearance.chain` | Appearance Chain | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/pbr_appearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `appearance.copy` | Copy Look | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/pbr_appearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `appearance.favorite` | Favorite Look | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/pbr_appearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `appearance.library` | Appearance Library | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/pbr_appearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `appearance.list` | List Appearances | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/pbr_appearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `appearance.paint` | Paint Appearance | `crates/engine/src/cmd/render_ui.rs` | `crates/engine/tests/unit/cmd/pbr_appearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `appearance.paste` | Paste Look | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/pbr_appearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `appearance.pick_up` | Pick Up Appearance | `crates/engine/src/cmd/render_ui.rs` | `crates/engine/tests/unit/cmd/pbr_appearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `appearance.replace` | Replace Appearance | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/cmd/pbr_appearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `engine.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `engine.commands` | List Commands | `crates/engine/src/cmd/inspect.rs` | `apps/solidcraft-cli/tests/commands_output.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `engine.describe` | Describe Command | `crates/engine/src/cmd/inspect.rs` | `crates/engine/tests/unit/schema/appearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `drawing.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `drawing.annotations.align` | Align Annotations | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4896 |
| `drawing.annotations.space` | Space Annotations | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4896 |
| `drawing.auto_center_mark.exclude` | Exclude Automatic Center Mark | `crates/engine/src/cmd/drawing_auto_mark.rs` | `crates/engine/tests/unit/drawing_dimension_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.auto_center_mark.include` | Include Automatic Center Mark | `crates/engine/src/cmd/drawing_auto_mark.rs` | `crates/engine/tests/unit/drawing_dimension_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.auto_center_mark.inspect` | Inspect Automatic Center Marks | `crates/engine/src/cmd/drawing_auto_mark.rs` | `crates/engine/tests/unit/drawing_dimension_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.auto_center_mark.set` | Set Automatic Center Marks | `crates/engine/src/cmd/drawing_auto_mark.rs` | `crates/engine/tests/unit/drawing_dimension_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.balloon` | Balloon | `crates/engine/src/cmd/drawing_ui.rs` | `crates/ui-egui/src/drawing_sheet_page_tests.rs` | same path | NOT VERIFIED | Planned, issue #3874 |
| `drawing.balloon.add` | Add Balloon | `crates/engine/src/cmd/drawing_balloon.rs` | `crates/engine/src/cmd/drawing_check_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.balloon.auto` | Auto Balloon | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #13067 |
| `drawing.balloon.delete` | Delete Balloon | `crates/engine/src/cmd/drawing_balloon.rs` | `crates/engine/src/cmd/drawing_view_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.balloon.edit` | Edit Balloon | `crates/engine/src/cmd/drawing_balloon.rs` | `crates/engine/src/cmd/drawing_check_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.balloon.inspect` | Inspect Balloon | `crates/engine/src/cmd/drawing_balloon.rs` | `crates/engine/src/cmd/drawing_dimension_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.balloon.repair` | Repair Balloon | `crates/engine/src/cmd/drawing_balloon.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.break.preview` | Preview View Breaks | `crates/engine/src/cmd/drawing_break.rs` | `crates/engine/src/cmd/drawing_break_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.center_line.add` | Add Center Line | `crates/engine/src/cmd/drawing_centre_line.rs` | `crates/engine/src/cmd/drawing_balloon_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.center_line.edit` | Edit Center Line | `crates/engine/src/cmd/drawing_centre_line.rs` | `crates/engine/src/cmd/drawing_balloon_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.center_line.inspect` | Inspect Center Line | `crates/engine/src/cmd/drawing_centre_line.rs` | `crates/engine/src/cmd/drawing_centre_mark_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.center_line.remove` | Remove Center Line | `crates/engine/src/cmd/drawing_centre_line.rs` | `crates/engine/src/cmd/drawing_centre_mark_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.center_mark.add` | Add Center Mark | `crates/engine/src/cmd/drawing_centre_mark.rs` | `crates/engine/src/cmd/drawing_dimension_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.center_mark.edit` | Edit Center Mark | `crates/engine/src/cmd/drawing_centre_mark.rs` | `crates/engine/src/drawing_scene_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.center_mark.inspect` | Inspect Center Mark | `crates/engine/src/cmd/drawing_centre_mark.rs` | `crates/engine/src/drawing_scene_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.center_mark.remove` | Remove Center Mark | `crates/engine/src/cmd/drawing_centre_mark.rs` | `crates/engine/src/drawing_scene_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.centre_mark` | Center Mark | `crates/engine/src/cmd/drawing_ui.rs` | `crates/ui-egui/src/drawing_sheet_page_tests.rs` | same path | NOT VERIFIED | Planned, issue #4896 |
| `drawing.check` | Check Drawing | `crates/engine/src/cmd/drawing_check.rs` | `crates/engine/src/cmd/drawing_dimension_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.check.planned` | Check Drawing | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4894 |
| `drawing.close` | Close Drawing | `crates/engine/src/cmd/drawing.rs` | `crates/engine/tests/unit/cmd/hole_callout_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.create` | Create Drawing | `crates/engine/src/cmd/drawing.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | PRESERVED | Passed in drawing_m2.json |
| `drawing.datum` | Datum Feature | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #26059 |
| `drawing.delete` | Delete Drawing | `crates/engine/src/cmd/drawing.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.dimension` | Drawing Dimension | `crates/engine/src/cmd/drawing_ui.rs` | `crates/engine/src/cmd/drawing_dimension_tests.rs` | same path | NOT VERIFIED | Planned, issue #4896 |
| `drawing.dimension.add` | Add Drawing Dimension | `crates/engine/src/cmd/drawing_dimension.rs` | `crates/engine/tests/unit/cmd/drawing_object_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.dimension.chain` | Chain | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4896 |
| `drawing.dimension.edit` | Edit Drawing Dimension | `crates/engine/src/cmd/drawing_dimension.rs` | `crates/engine/tests/unit/cmd/tolerance_stack_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.dimension.from_model` | Model Dimensions | `crates/engine/src/cmd/drawing_model_dimensions.rs` | `crates/engine/src/cmd/drawing_view_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.dimension.from_model.planned` | Model Dimensions | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #13054 |
| `drawing.dimension.inspect` | Inspect Drawing Dimension | `crates/engine/src/cmd/drawing_dimension.rs` | `crates/engine/tests/unit/cmd/drawing_object_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.dimension.repair` | Repair Drawing Dimension | `crates/engine/src/cmd/drawing_dimension.rs` | `crates/engine/tests/unit/cmd/tolerance_stack_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.dimension.suggest` | Suggest | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4896 |
| `drawing.dimension.tidy` | Tidy | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4896 |
| `drawing.export` | Export Sheet | `crates/engine/src/cmd/drawing_export.rs` | `crates/engine/src/cmd/drawing_balloon_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.fill.delete` | Delete Sheet Fill | `crates/engine/src/cmd/drawing_fill.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.fill.edit` | Edit Sheet Fill | `crates/engine/src/cmd/drawing_fill.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.fill.inspect` | Inspect Sheet Fill | `crates/engine/src/cmd/drawing_fill.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.fill.profiles` | List Fill Profiles | `crates/engine/src/cmd/drawing_fill.rs` | `crates/engine/src/cmd/drawing_check_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.gdt` | Feature Control Frame | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #26059 |
| `drawing.hatch` | Hatch | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #7062 |
| `drawing.hole_callout` | Hole Callout | `crates/engine/src/cmd/hole_callout.rs` | `crates/engine/tests/unit/cmd/hole_callout_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.hole_callout.planned` | Hole Callout | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4896 |
| `drawing.image` | Insert Image | `crates/engine/src/cmd/drawing_ui.rs` | `crates/ui-egui/src/drawing_sheet_page_tests.rs` | same path | NOT VERIFIED | Planned, issue #4894 |
| `drawing.image.add` | Add Image | `crates/engine/src/cmd/drawing_image.rs` | `crates/engine/src/cmd/drawing_check_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.inspect` | Inspect Drawing | `crates/engine/src/cmd/drawing.rs` | `crates/engine/src/cmd/drawing_balloon_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.leader` | Leader Note | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4896 |
| `drawing.line` | Drawing Line | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4890 |
| `drawing.list` | List Drawings | `crates/engine/src/cmd/drawing.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.note` | Drawing Note | `crates/engine/src/cmd/drawing_ui.rs` | `crates/ui-egui/src/drawing_sheet_page_tests.rs` | same path | NOT VERIFIED | Planned, issue #4896 |
| `drawing.note.add` | Add Note | `crates/engine/src/cmd/drawing_note.rs` | `crates/engine/tests/unit/cmd/drawing_object_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.note.chamfer` | Chamfer Note | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #13028 |
| `drawing.note.delete` | Delete Note | `crates/engine/src/cmd/drawing_note.rs` | `crates/engine/src/cmd/drawing_template_import_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.note.edit` | Edit Note | `crates/engine/src/cmd/drawing_note.rs` | `crates/engine/src/cmd/drawing_check_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.note.inspect` | Inspect Note | `crates/engine/src/cmd/drawing_note.rs` | `crates/engine/src/cmd/drawing_centre_mark_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.open` | Open Drawing | `crates/engine/src/cmd/drawing.rs` | `crates/engine/tests/unit/cmd/tolerance_stack_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.parts_list` | Parts List | `crates/engine/src/cmd/drawing_ui.rs` | `crates/ui-egui/src/drawing_sheet_page_tests.rs` | same path | NOT VERIFIED | Planned, issue #3874 |
| `drawing.parts_list.renumber` | Renumber | `crates/engine/src/cmd/drawing_table.rs` | `crates/engine/src/cmd/drawing_table_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.pattern.delete` | Delete Fill Pattern | `crates/engine/src/cmd/drawing_fill.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.pattern.import` | Import Fill Pattern | `crates/engine/src/cmd/drawing_fill.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.pattern.inspect` | Inspect Fill Pattern | `crates/engine/src/cmd/drawing_fill.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.print` | Print Drawing | `crates/engine/src/cmd/drawing_export.rs` | `crates/engine/src/cmd/drawing_export_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.properties` | Drawing Properties | `crates/engine/src/cmd/drawing.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.properties.remove` | Remove Drawing Property | `crates/engine/src/cmd/drawing.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.properties.set` | Change Drawing Properties | `crates/engine/src/cmd/drawing.rs` | `crates/engine/src/cmd/drawing_template_import_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.replace_model` | Replace Model | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #13029 |
| `drawing.resources` | Browse Drawing Resources | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4894 |
| `drawing.revise` | Issue Revision | `crates/engine/src/cmd/drawing_revision.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.revise.planned` | Issue Revision | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #3874 |
| `drawing.revision` | Add Drawing Revision | `crates/engine/src/cmd/drawing_revision.rs` | `crates/engine/src/cmd/drawing_revision_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.revision.add` | Add Revision | `crates/engine/src/cmd/drawing_revision.rs` | `crates/engine/tests/unit/cmd/drawing_object_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.revision.delete` | Delete Revision | `crates/engine/src/cmd/drawing_revision.rs` | `crates/engine/tests/unit/schema/drawing_revision_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.revision.edit` | Edit Revision | `crates/engine/src/cmd/drawing_revision.rs` | `crates/engine/tests/unit/schema/drawing_revision_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.revision.tag.add` | Add Revision Tag | `crates/engine/src/cmd/drawing_revision.rs` | `crates/engine/tests/unit/cmd/drawing_object_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.revision.tag.add.planned` | Revision Tag | `crates/engine/src/cmd/drawing_ui.rs` | `crates/ui-egui/src/drawing_sheet_page_tests.rs` | same path | NOT VERIFIED | Planned, issue #3874 |
| `drawing.revision.tag.delete` | Delete Revision Tag | `crates/engine/src/cmd/drawing_revision.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.revision.tag.edit` | Edit Revision Tag | `crates/engine/src/cmd/drawing_revision.rs` | `crates/ui-egui/src/drawing_sheet_page_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.revision_table` | Revision Table | `crates/engine/src/cmd/drawing_table.rs` | `crates/engine/src/cmd/drawing_table_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.scene` | Draw Sheet | `crates/engine/src/cmd/drawing_scene.rs` | `crates/engine/src/cmd/drawing_balloon_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.scene.hit` | What Is Under a Point | `crates/engine/src/cmd/drawing_scene.rs` | `crates/engine/src/drawing_scene_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.scene.line` | Line Under a Point | `crates/engine/src/cmd/drawing_scene.rs` | `crates/engine/src/cmd/drawing_dimension_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.set` | Drawing Settings | `crates/engine/src/cmd/drawing.rs` | `crates/engine/tests/unit/schema/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.sheet.add` | Add Sheet | `crates/engine/src/cmd/drawing_sheet.rs` | `crates/engine/tests/unit/schema/drawing_sheet_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.sheet.delete` | Delete Sheet | `crates/engine/src/cmd/drawing_sheet.rs` | `crates/engine/tests/unit/schema/drawing_sheet_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.sheet.reorder` | Reorder Sheets | `crates/engine/src/cmd/drawing_sheet.rs` | `crates/engine/tests/unit/schema/drawing_sheet_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.sheet.set` | Sheet Settings | `crates/engine/src/cmd/drawing_sheet.rs` | `crates/engine/tests/unit/schema/drawing_sheet_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.sheet_sketch` | Sheet Sketch | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #5425 |
| `drawing.sketch.create` | Create Sheet Sketch | `crates/engine/src/cmd/drawing_sketch.rs` | `crates/engine/tests/unit/cmd/component_drag_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.sketch.edit` | Edit Sheet Sketch | `crates/engine/src/cmd/drawing_sketch.rs` | `crates/engine/src/cmd/drawing_template_import_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.sketch.fill` | Fill Sheet Sketch | `crates/engine/src/cmd/drawing_fill.rs` | `crates/engine/src/cmd/drawing_check_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.sketch.inspect` | Inspect Sheet Sketch | `crates/engine/src/cmd/drawing_sketch.rs` | `crates/engine/src/cmd/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.status` | Drawing Status | `crates/engine/src/cmd/drawing_scene.rs` | `crates/engine/src/cmd/drawing_dimension_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.surface_texture` | Surface Texture | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #7258 |
| `drawing.symbol.define` | Define Symbol | `crates/engine/src/cmd/drawing_symbol.rs` | `crates/engine/src/cmd/drawing_check_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.symbol.delete` | Delete Symbol | `crates/engine/src/cmd/drawing_symbol.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.symbol.edit` | Edit Symbol | `crates/engine/src/cmd/drawing_symbol.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.table.add` | Add Table | `crates/engine/src/cmd/drawing_table.rs` | `crates/engine/tests/unit/cmd/drawing_object_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.table.delete` | Delete Table | `crates/engine/src/cmd/drawing_table.rs` | `crates/engine/src/cmd/drawing_balloon_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.table.edit` | Edit Table | `crates/engine/src/cmd/drawing_table.rs` | `crates/engine/src/cmd/drawing_balloon_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.table.edit.planned` | Edit Table | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #3874 |
| `drawing.table.inspect` | Inspect Table | `crates/engine/src/cmd/drawing_table.rs` | `crates/engine/src/cmd/drawing_balloon_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.template.apply` | Apply Drawing Template | `crates/engine/src/cmd/drawing.rs` | `crates/engine/tests/unit/schema/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.template.list` | List Drawing Templates | `crates/engine/src/cmd/drawing.rs` | `crates/engine/tests/unit/schema/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.template.save` | Save as Drawing Template | `crates/engine/src/cmd/drawing.rs` | `crates/engine/tests/unit/schema/drawing_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.title_block.logo` | Title Block Logo | `crates/engine/src/cmd/drawing_image.rs` | `crates/engine/src/drawing_pictures_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.update` | Update Drawing | `crates/engine/src/cmd/drawing_scene.rs` | `crates/engine/src/cmd/drawing_balloon_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.update.planned` | Update Drawing | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4892 |
| `drawing.view.auxiliary` | Auxiliary View | `crates/engine/src/cmd/drawing_view.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.view.auxiliary.planned` | Auxiliary View | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #13044 |
| `drawing.view.base` | Base View | `crates/engine/src/cmd/drawing_view.rs` | `crates/engine/tests/unit/cmd/drawing_object_tests.rs` | same path | PRESERVED | Passed in drawing_m2.json |
| `drawing.view.base.planned` | Base View | `crates/engine/src/cmd/drawing_ui.rs` | `crates/ui-egui/tests/icon_audit.rs` | same path | NOT VERIFIED | Planned, issue #4816 |
| `drawing.view.break` | Break View | `crates/engine/src/cmd/drawing_break.rs` | `crates/engine/src/cmd/drawing_break_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.view.copy_to_sheet` | Copy View to Sheet | `crates/engine/src/cmd/drawing_view.rs` | `crates/engine/src/cmd/drawing_balloon_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.view.copy_to_sheet.planned` | Copy to sheet | `crates/engine/src/cmd/drawing_ui.rs` | `crates/ui-egui/src/drawing_sheet_page_tests.rs` | same path | NOT VERIFIED | Planned, issue #4894 |
| `drawing.view.detail` | Detail View | `crates/engine/src/cmd/drawing_view.rs` | `crates/engine/src/cmd/drawing_check_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.view.detail.planned` | Detail View | `crates/engine/src/cmd/drawing_ui.rs` | `crates/ui-egui/src/drawing_sheet_page_tests.rs` | same path | NOT VERIFIED | Planned, issue #4816 |
| `drawing.view.draft` | Draft View | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4894 |
| `drawing.view.edit` | Edit Drawing View | `crates/engine/src/cmd/drawing_view.rs` | `crates/engine/tests/unit/cmd/tolerance_stack_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.view.flat` | Flat Pattern View | `crates/engine/src/cmd/drawing_view.rs` | `crates/engine/src/cmd/drawing_dimension_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.view.flat_pattern` | Flat Pattern View | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #13030 |
| `drawing.view.inspect` | Inspect Drawing View | `crates/engine/src/cmd/drawing_view.rs` | `crates/engine/src/cmd/drawing_balloon_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.view.move` | Move View | `crates/engine/src/cmd/drawing_view.rs` | `crates/engine/src/cmd/drawing_check_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.view.move_to_sheet` | Move View to Sheet | `crates/engine/src/cmd/drawing_view.rs` | `crates/engine/src/cmd/drawing_sheet_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.view.move_to_sheet.planned` | Move to sheet | `crates/engine/src/cmd/drawing_ui.rs` | `crates/ui-egui/src/drawing_sheet_page_tests.rs` | same path | NOT VERIFIED | Planned, issue #4894 |
| `drawing.view.pictorial` | Pictorial View | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #13044 |
| `drawing.view.projected` | Projected View | `crates/engine/src/cmd/drawing_view.rs` | `crates/engine/tests/unit/cmd/drawing_object_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.view.projected.planned` | Projected View | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4816 |
| `drawing.view.projection_for` | Projected View at Point | `crates/engine/src/cmd/drawing_view.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.view.section` | Section View | `crates/engine/src/cmd/drawing_view.rs` | `crates/engine/src/cmd/drawing_dimension_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.view.section.planned` | Section View | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4816 |
| `drawing.view.snapshot` | Drawing View Snapshot | `crates/engine/src/cmd/drawing_view.rs` | `crates/engine/tests/unit/schema/drawing_view_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.view.standard` | Standard Views | `crates/engine/src/cmd/drawing_view.rs` | `crates/engine/src/cmd/drawing_export_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `drawing.views.align` | Align Views | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #4894 |
| `drawing.weld` | Weld | `crates/engine/src/cmd/drawing_ui.rs` | No literal found | same path | NOT VERIFIED | Planned, issue #7259 |

## `library.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `library.apply` | Apply Local Library Entry | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.export` | Export Design Library | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/cmd/material_card_persistence_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `library.inspect` | Inspect Local Library | `crates/engine/src/cmd/libraries.rs` | `crates/engine/tests/unit/schema/libraries_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `tab.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `tab.layout.apply` | Apply View Layout | `crates/engine/src/cmd/tab_layouts.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.layout.list` | List Saved View Layouts | `crates/engine/src/cmd/tab_layouts.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.layout.remove` | Remove Saved View Layout | `crates/engine/src/cmd/tab_layouts.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.layout.rename` | Rename Saved View Layout | `crates/engine/src/cmd/tab_layouts.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.layout.save` | Save View Layout | `crates/engine/src/cmd/tab_layouts.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.activate` | Show View | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.beside` | Show View Beside | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.close` | Close View | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.close_others` | Close Other Views | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.close_right` | Close Views to the Right | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.collapse` | Collapse Views | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.duplicate` | Duplicate View | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.equal_sizes` | Equal Sizes | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.layout` | Show Views Together | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.link` | Link Cameras Between Views | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.list` | List Views | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.move` | Move View | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.move_to_window` | Move View to Window | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.open` | Open Another View | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.pop_out` | Open View in New Window | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.rename` | Rename View | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.reopen` | Reopen Closed View | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.view.reset_cameras` | Reset All Cameras | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.window.clean` | Clean Window (Present) | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.window.close` | Close Window | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.window.focus` | Show Window | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.window.list` | List Windows | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.window.move_to_display` | Move Window to Display | `crates/engine/src/cmd/tab_views.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.window.options` | Get Window Options | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.window.rename` | Rename Window | `crates/engine/src/cmd/tab_views.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `tab.window.set_options` | Set Window Options | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `window.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `window.options.use_as_default` | Use Window Options as Default | `crates/engine/src/cmd/tab_views.rs` | `crates/engine/tests/unit/schema/tab_views_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `settings.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `settings.profile.apply` | Apply Settings Profile | `crates/engine/src/cmd/settings.rs` | `crates/engine/tests/unit/schema/settings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `settings.profile.delete` | Delete Settings Profile | `crates/engine/src/cmd/settings.rs` | `crates/engine/tests/unit/schema/settings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `settings.profile.export` | Export Settings Profile | `crates/engine/src/cmd/settings.rs` | `crates/engine/tests/unit/schema/settings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `settings.profile.import` | Import Settings Profile | `crates/engine/src/cmd/settings.rs` | `crates/engine/tests/unit/schema/settings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `settings.profile.list` | Settings Profiles | `crates/engine/src/cmd/settings.rs` | `crates/engine/tests/unit/schema/settings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `settings.profile.rename` | Rename Settings Profile | `crates/engine/src/cmd/settings.rs` | `crates/engine/tests/unit/schema/settings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `settings.profile.save` | Save Settings Profile | `crates/engine/src/cmd/settings.rs` | `crates/engine/tests/unit/schema/settings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `diagnostics.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `diagnostics.crash_report` | Crash Report | `crates/engine/src/cmd/diagnostics.rs` | `crates/engine/src/schema/diagnostics_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `diagnostics.crash_reports` | Crash Reports | `crates/engine/src/cmd/diagnostics.rs` | `crates/engine/src/plugin/tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `diagnostics.crash_reports.clear` | Delete Crash Reports | `crates/engine/src/cmd/diagnostics.rs` | `crates/engine/src/schema/diagnostics_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `diagnostics.crash_test` | Crash Test | `crates/engine/src/cmd/diagnostics.rs` | `crates/engine/src/crash_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `diagnostics.profile` | Profile | `crates/engine/src/cmd/diagnostics.rs` | `crates/engine/src/schema/diagnostics_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `diagnostics.report_issue` | Report an Issue | `crates/engine/src/cmd/diagnostics.rs` | `crates/engine/src/schema/diagnostics_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `diagnostics.report_issue_status` | Report Status | `crates/engine/src/cmd/diagnostics.rs` | `crates/engine/src/schema/diagnostics_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `diagnostics.validation` | Validation | `crates/engine/src/cmd/diagnostics.rs` | `crates/engine/tests/unit/cmd/revolve_convention_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |

## `render.*`

| Command ID | Original label | Upstream implementation | Original test or example | FORMA implementation | Status | Result or limit |
| --- | --- | --- | --- | --- | --- | --- |
| `render.aging.describe` | Layered Surface Aging | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_info_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.backends` | Render Backends | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_info_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.batch` | Render All Shots | `crates/engine/src/cmd/render_ui.rs` | `crates/engine/src/cmd/render/job_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.camera.fit` | Frame Render Subject | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_camera_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.camera.get` | Inspect Render Camera | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_camera_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.camera.set` | Set Render Camera | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_camera_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.cancel` | Cancel Render | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_jobs_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.coat.bind` | Save Clear Coat | `crates/engine/src/cmd/render.rs` | `crates/engine/src/cmd/render/job_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.coat.unbind` | Remove Clear Coat | `crates/engine/src/cmd/render.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.compare` | Compare Images | `crates/engine/src/cmd/render_ui.rs` | `crates/ui-egui/src/render_workspace_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.compare.divider` | Move Render Comparison Divider | `crates/engine/src/cmd/render_ui.rs` | No literal found | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.effects.describe` | Lens and Creative Effects | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_info_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.environment.set` | Set Render Environment | `crates/engine/src/cmd/render.rs` | `crates/engine/src/cmd/render/settings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.export` | Export Render Image | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_jobs_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.hdr.inspect` | Inspect HDR Source | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_hdr_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.library.appearance.apply` | Apply Library Opaque Appearance | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.library.describe` | Inspect Render Library Resource | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.library.environment.apply` | Apply Built-in HDR Environment | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.library.list` | Browse Render Library | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.library.physical.prepare` | Prepare Physical Reference | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.library.preview` | Inspect Render Library Source | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.library.studio.apply` | Apply Authored Studio Lights | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.library.studio.prepare` | Prepare Authored Studio Lights | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.library.surface.bind` | Save Surface Binding | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_bindings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.library.surface.prepare` | Prepare Authored Surface Maps | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.library.surface.unbind` | Remove Surface Binding | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_bindings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.library.targets` | Find Render Library Targets | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.lights.add` | Add Light | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/cmd/render/light_union_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.lights.duplicate` | Duplicate Render Light | `crates/engine/src/cmd/render.rs` | `crates/engine/src/cmd/render/settings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.lights.list` | List Render Lights | `crates/engine/src/cmd/render.rs` | `crates/engine/src/cmd/render/settings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.lights.mute` | Mute Light | `crates/engine/src/cmd/render_ui.rs` | `crates/engine/src/cmd/render/settings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.lights.remove` | Remove Render Light | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/cmd/render/light_union_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.lights.set` | Set Render Light | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/cmd/render/light_union_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.lights.solo` | Solo Light | `crates/engine/src/cmd/render_ui.rs` | `crates/engine/src/cmd/render/settings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.optics.bind` | Save Optical Binding | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_bindings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.optics.unbind` | Remove Optical Binding | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_bindings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.output.size` | Set Render Output Size | `crates/engine/src/cmd/render_ui.rs` | `crates/engine/tests/unit/schema/render_ui_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.preflight` | Check Render Request | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/cmd/render/light_union_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.preflight.copy` | Copy Render Check Report | `crates/engine/src/cmd/render_ui.rs` | `crates/ui-egui/src/render_workspace_inspector_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.preset.apply` | Apply Native Studio | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_presets_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.preset.resolve` | Review Native Studio | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_presets_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.quality.prepare` | Review Fixed Sampling Budget | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_presets_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.result.close` | Close Render Image | `crates/engine/src/cmd/render_ui.rs` | `crates/engine/tests/unit/schema/render_ui_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.result.copy` | Copy Render Image | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_jobs_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.result.discard` | Discard Render Result | `crates/engine/src/cmd/render_ui.rs` | `crates/ui-egui/src/render_workspace_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.result.pin` | Retain Displayed Render Result | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_jobs_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.result.regrade` | Regrade Linear Master | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_jobs_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.result.select` | Select Render Result | `crates/engine/src/cmd/render_ui.rs` | `crates/ui-egui/src/render_workspace_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.result.view` | View Render Image | `crates/engine/src/cmd/render_ui.rs` | `crates/engine/tests/unit/schema/render_ui_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.scene` | Inspect Render Scene | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_info_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.settings.apply` | Apply Render Camera | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_camera_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.settings.capture_hdr` | Save Render Settings with HDR | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_hdr_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.settings.get` | Render Settings | `crates/engine/src/cmd/render.rs` | `crates/engine/src/cmd/render/settings_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.settings.set` | Save Render Settings | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/cmd/pbr_appearance_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.shot.duplicate` | Duplicate Render Shot | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_shots_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.shot.remove` | Remove Render Shot | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_shots_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.shot.rename` | Rename Render Shot | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_shots_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.stage.backdrop` | Save Physical Render Background | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_stage_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.stage.clear` | Remove Render Stage | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_stage_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.stage.ground` | Save Render Ground | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_stage_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.start` | Render Image | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/cmd/render/light_union_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.status` | Render Progress | `crates/engine/src/cmd/render.rs` | `crates/engine/tests/unit/schema/render_jobs_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.surface.import` | Import Surface Maps | `crates/engine/src/cmd/render.rs` | `crates/engine/src/cmd/render/library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.texture.list` | List Embedded Surface Images | `crates/engine/src/cmd/render.rs` | `crates/engine/src/cmd/render/library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
| `render.texture.remove` | Remove Embedded Surface Image | `crates/engine/src/cmd/render.rs` | `crates/engine/src/cmd/render/library_tests.rs` | same path | NOT VERIFIED | Schema matched, behaviour untested |
