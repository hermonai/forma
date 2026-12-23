![FORMA · Engineering, Reimagined.](assets/branding/web/source/og.png)

# FORMA

**AI-Native Engineering Design Environment**

A Hephaestus Product · Powered by Hermon AI

Design a parametric part in FORMA Studio, change a dimension from a script, then ask an agent to inspect the same design. The desktop, browser, CLI and Model Context Protocol (MCP) server use a shared command registry. The feature history stays editable.

[Start building](docs/building.md) · [Command catalog](docs/features.md) · [Agent integration](docs/mcp.md) · [Migration report](docs/migration/UPSTREAM-CAPABILITY-PARITY.md) · [Git change summary](docs/migration/CHANGE-SUMMARY.md)

## Make a bracket

This is a source preview. Install Rust with rustup and let the pinned toolchain in this checkout select the compiler. See the [build guide](docs/building.md) for OS dependencies. From the repository root, build the two native applications.

```sh
cargo build --locked -p forma-studio -p forma-cli
export PATH="$PWD/target/debug:$PATH"
forma version
forma run examples/bracket.json --save bracket.sc --out bracket.step
forma inspect bracket.sc
forma snapshot bracket.sc --out bracket.png
forma-studio bracket.sc
```

Open [the recipe](examples/bracket.json) and change the width expression. Run it again with a different output path. Compare the resulting dimensions and volume before approving the change.

![The sample in FORMA Studio](docs/screenshots/sample-plate.png)

## Choose an interface

| Surface | Start here | Use it for |
|---|---|---|
| FORMA Studio | `cargo run --locked -p forma-studio -- --sample` | Sketching, editing features, assembling and drawing |
| Web | `cd apps/forma-web && trunk serve` | Local browser session with the WebAssembly engine |
| CLI | `forma --help` and `forma commands` | Headless modelling, measurement, rendering and conversion |
| FORMA Agent | `forma mcp` | A stdio MCP server for a client of your choice |
| Python | [Typed Python client](docs/python-api.md) | Automation using the same command definitions |
| Extensions | [Plugin runtime](docs/plugin-runtime.md) | WebAssembly plugins with declared capabilities |

No hosted service or model subscription is needed to run the example. A conversational agent needs a compatible client or provider configured by its operator.

## Review an agent change

Configure a stdio server with the absolute path to the built `forma` binary as its command and `["mcp"]` as its arguments. For the running desktop use [connected mode](docs/mcp.md). Grant access only to the project folder you intend to share.

1. Read `forma://review` for the active document, revision, measurements and selection.
2. Ask the agent to propose commands and state the quantities it expects to change. Review the plan before allowing edits.
3. Run the approved commands through the existing tools. Read the resource again and compare the reported values. Keep the input file, command parameters and results with your review.

The resource checks document identity and revision during each read. It does not certify structural performance or manufacturing suitability. [Review protocol and limits](docs/architecture/AGENT-ARCHITECTURE.md)

## Engineering workflows

- Draw constrained sketches and build extrusions, revolves, sweeps, lofts, holes, fillets, shells and patterns. Inspect the timeline and rebuild with changed parameters.
- Work with surfaces, sheet metal, plastic features, frame members and welds. Assemble components with joints, study motion, inspect interference and produce a bill of materials.
- Prepare drawings and render views with materials and lighting. Export drawing views to PDF, SVG, PNG or DXF. Inspect manufacturing features against the [capability notes](docs/capabilities.md) before relying on them.
- Save native `.sc` projects and open legacy `.solidcraft` files. Exchange geometry using STEP, IGES, STL, OBJ, 3MF, glTF and OpenUSD. See the [format notes](docs/capabilities.md) for import limitations, FreeCAD and Rhino readers, and URDF export.

## Under the hood

Studio and the browser reuse the egui workspace. CLI and MCP call the engine through structured commands. The document owns feature history. The kernel adapter delegates geometric work to solidcore. Rendering and exchange operate on that shared state. See [architecture](docs/architecture/OVERVIEW.md), [developer checks](docs/development/TESTING.md) and [design compatibility](docs/migration/BACKWARD-COMPATIBILITY.md).

[Product guide](docs/product/PRODUCT-OVERVIEW.md) · [Parity and limitations](docs/migration/UPSTREAM-CAPABILITY-PARITY.md) · [Contribute](CONTRIBUTING.md) · [Roadmap](ROADMAP.md) · [Support](SUPPORT.md) · [Security](SECURITY.md) · [Release notes](CHANGELOG.md)

## Origin and licensing

FORMA is an independent fork of [SolidCraft](https://github.com/tangency-labs/solidcraft/tree/8e6f263d7b086595e72bc1db0c9b8f4efe366680). Credit for inherited code belongs to the upstream contributors. Upstream maintainers do not sponsor or endorse FORMA.

The code is available under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE). The upstream [brand licence](LICENSE-BRAND) remains with its historical material. FORMA artwork has [separate provenance](docs/brand/BRAND-GUIDELINES.md). See [NOTICE](NOTICE), [asset credits](ATTRIBUTION.md), [third-party licences](THIRD-PARTY-LICENSES.txt) and [disclaimer](DISCLAIMER.md).
