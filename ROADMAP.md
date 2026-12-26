# FORMA roadmap

## Agentic engineering

| Stage | Capability | Acceptance test |
| --- | --- | --- |
| Available in source | [Revision-aware checks and parameter studies](docs/engineering-studies.md) | Reproduce the bracket study in a clean checkout. The narrowest candidate fails despite its lower mass. |
| Available in source | [Body limits, material checks and keep-out screening](docs/engineering-studies.md#5-check-the-case-and-lid-separately) | Detect a material substitution and flag a possible harness overlap. |
| Available in source | [Multiple objectives and adaptive trials](docs/engineering-studies.md#6-compare-competing-objectives) | Show the four enclosure trade-offs and locate a bracket width transition within 0.01 mm. |
| Next | Detailed clearance analysis | Resolve possible bounding-box overlaps against actual part geometry. |
| Next | A review screen in Studio | Show proposed expressions, baseline and candidate measurements, and what remains untested. Require explicit approval to apply a proposal. |
| Release work | Cross-platform consistency | Exercise file migration, signed installers, browser caches and device-specific rendering on supported platforms. |

Geometry work includes the [tapered fillet discrepancy and legacy reference failures](docs/migration/REGRESSION-REPORT.md). Keep the independent reference values fixed while investigating the underlying operations.

## What FORMA is

FORMA is open-source parametric 3D CAD written in Rust. You can sketch a part, constrain it,
build features and change a parameter to rebuild the timeline. The desktop app, browser app,
command-line tool and MCP server share the same modelling commands. [Build the browser app](https://github.com/hermonai/forma/tree/main/apps/forma-web).

## Works today

- Model parts with constrained sketches, extrude, revolve, loft, sweep, holes, threads, patterns
  and blends. Drive dimensions with parameters and configurations. [Modelling guide](docs/book/src/guide/features.md) · [Parameters](docs/book/src/guide/parameters.md)
- Build surfaces with patch, trim, stitch and thicken. Model sheet-metal flanges and hems,
  unfold a part and export a flat pattern to DXF. [Command reference](docs/features.md) · [Sheet metal](docs/book/src/guide/sheet-metal.md)
- Place components in assemblies, connect them with joints, and create motion studies and
  exploded views. [Assemblies](docs/book/src/guide/assemblies.md)
- Create drawing sheets with projected and section views, dimensions, balloons and title
  blocks. Export sheets as PDF, SVG, PNG or DXF. Render product images with materials, studio
  lighting and environment maps. [Command reference](docs/features.md) · [Render workspace](docs/render-workspace.md)
- Exchange solids and assemblies through STEP, read FreeCAD and Rhino designs, and exchange
  meshes through 3MF, STL and OBJ. Desktop **Send to Slicer** passes selected bodies to a
  slicer. The guide lists read and write support for each format and the handoff options.
  [Import and export](docs/book/src/guide/files.md)

## Engineering areas

The [capability inventory](docs/migration/UPSTREAM-CAPABILITY-PARITY.md) separates tested workflows from registered operations. Expand coverage across drawings, surface models, assemblies, fabrication, simulation and exchanges with specialist tools. Add a repeatable example and a measurable criterion for each claim.

## Next

The plan is to add CamCraft as a workspace inside FORMA for CNC machining.
The [Craft bridge proposal](docs/rfcs/0001-craft-bridge.md) describes an earlier plan
for two separate applications.

Other proposed work and its discussion can be found in the [full milestone list](https://github.com/hermonai/forma/milestones)
and the [issue tracker](https://github.com/hermonai/forma/issues).

## How releases work

- Check [release history](https://github.com/hermonai/forma/releases) for published downloads and notes. This source preview can be built locally.
- FORMA offers an update when a newer stable release is available. You choose whether
  to install it. The available options depend on your platform and package.
  [Updates and privacy](docs/book/src/guide/updates.md)
- Current builds upgrade older design formats on open. A design saved in a newer format opens
  with a warning. A feature this build cannot read stays on the timeline with an error.
  Saving preserves the newer format number and the data this build cannot read.
  [Design file compatibility](docs/book/src/guide/files.md)

## Licence

FORMA is available under the [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE) licence,
at your option. Versions already released stay available under those licences permanently.

## How to follow along

- [Developer roadmap, known limitations and historical plans](docs/roadmap-detail.md)
- [Contributing](CONTRIBUTING.md)
- [FORMA issues](https://github.com/hermonai/forma/issues)
