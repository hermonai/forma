![FORMA · Engineering, Reimagined.](assets/branding/web/source/og.png)

# FORMA

**Parametric design and engineering review for people and agents**

A Hephaestus Product · Powered by Hermon AI

Build a bracket in FORMA Studio. Give an agent its width tolerance and mass budget. Compare alternative dimensions, see why a lighter part was rejected and decide which version to keep.

The desktop, browser, command line and Model Context Protocol (MCP) server use the same modelling commands. The feature history stays editable. The engineering checks run locally, with or without an AI model.

[Start building](docs/building.md) · [Command catalog](docs/features.md) · [Agent integration](docs/mcp.md) · [Architecture](ARCHITECTURE.md) · [Engineering studies](docs/engineering-studies.md) · [Verification](docs/migration/AGENTIC-FORMA.md)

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

## Test a design brief

Use the [saved bracket recipe](examples/bracket.json) above. The brief calls for one body, a width of 60 ± 0.1 mm, a mass at or below 30 g and limits on the remaining dimensions and volume. The comparison uses Python 3.11 or newer.

```sh
forma inspect bracket.sc --requirements examples/engineering/bracket-limits.json
python3 scripts/forma-study.py bracket.sc examples/engineering/bracket-limits.json \
  examples/engineering/bracket-variants.json --minimize mass_g
```

The 58 mm candidate reduces mass but misses the width limit. The study compares every alternative with the unchanged file and ranks only passing designs. Use [the worked example](docs/engineering-studies.md) to interpret the margins and review the assumptions.

### Explore the design space

Ask an agent to find a lighter bracket and show how much tolerance it gives up. Each trial starts with the original file. Measurements guide the next width to test.

```sh
python3 scripts/forma-study.py bracket.sc examples/engineering/bracket-limits.json \
  examples/engineering/bracket-search.json --refine --minimize mass_g \
  --maximize-margin size_y_mm --review-html bracket-review.html > bracket-study.json
```

Open `bracket-review.html` locally to compare measured alternatives. Select a design to see its margins. With competing objectives, FORMA keeps the trade-offs visible for human review. The [enclosure study](docs/engineering-studies.md#6-compare-competing-objectives) also checks individual components, material names, densities and a reserved space for a cable.

![The sample in FORMA Studio](docs/screenshots/sample-plate.png)

## Choose an interface

| Surface | Start here | Use it for |
|---|---|---|
| FORMA Studio | `cargo run --locked -p forma-studio -- --sample` | Sketching, editing features, assembling and drawing |
| Web | `cd apps/forma-web && trunk serve` | Local browser session with the WebAssembly engine |
| CLI | `forma --help` and `forma commands` | Headless modelling, measurement, rendering and conversion |
| FORMA Agent | `forma mcp` | A stdio MCP server for a client of your choice |
| Wish Pro engine | `forma wish` | One design served to [Wish Pro](docs/wish-engine.md), which starts it itself |
| Python | [Typed Python client](docs/python-api.md) | Automation using the same command definitions |
| Extensions | [Plugin runtime](docs/plugin-runtime.md) | WebAssembly plugins with declared capabilities |

No hosted service or model subscription is needed to run the example. A conversational agent needs a compatible client or provider configured by its operator.

## Review an agent change

Configure a stdio server with the absolute path to the built `forma` binary as its command and `["mcp"]` as its arguments. For the running desktop use [connected mode](docs/mcp.md). Grant access only to the project folder you intend to share.

1. Read `forma://review` for the active document, revision, measurements and selection.
2. Ask the agent to propose commands and state the quantities it expects to change. Review the plan before allowing edits.
3. Use `check_requirements` to measure the baseline. Run the approved commands and repeat the check. Read the resource again and compare the reported values. Keep the input file, command parameters and results with your review.

The resource checks document identity and revision during each read. It does not certify structural performance or manufacturing suitability. [Review protocol and limits](docs/architecture/AGENT-ARCHITECTURE.md)

## Engineering workflows

- Draw constrained sketches and build extrusions, revolves, sweeps, lofts, holes, fillets, shells and patterns. Inspect the timeline and rebuild with changed parameters.
- Work with surfaces, sheet metal, plastic features, frame members and welds. Assemble components with joints, study motion, inspect interference and produce a bill of materials.
- Prepare drawings and render views with materials and lighting. Export drawing views to PDF, SVG, PNG or DXF. Inspect manufacturing features against the [capability notes](docs/capabilities.md) before relying on them.
- Save native `.sc` projects and open [earlier designs](docs/compatibility.md). Exchange geometry using STEP, IGES, STL, OBJ, 3MF, glTF and OpenUSD. See the [format notes](docs/capabilities.md) for import limitations, FreeCAD and Rhino readers, and URDF export.

## Under the hood

Studio and the browser reuse the egui workspace. CLI and MCP call the engine through structured commands. The document owns feature history. The kernel adapter delegates geometric work to solidcore. Rendering and exchange operate on that shared state. See [architecture](docs/architecture/OVERVIEW.md), [developer checks](docs/development/TESTING.md) and [design compatibility](docs/migration/BACKWARD-COMPATIBILITY.md).

[Product guide](docs/product/PRODUCT-OVERVIEW.md) · [Parity and limitations](docs/migration/UPSTREAM-CAPABILITY-PARITY.md) · [Contribute](CONTRIBUTING.md) · [Roadmap](ROADMAP.md) · [Support](SUPPORT.md) · [Security](SECURITY.md) · [Release notes](CHANGELOG.md)

## Origin and licensing

FORMA is an independent fork. The [project history](docs/migration/INITIAL-REPOSITORY-ASSESSMENT.md) records its origin and the [attribution review](docs/migration/LICENSING-AUDIT.md) identifies inherited contributions.

The code is available under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE). The upstream [brand licence](LICENSE-BRAND) remains with its historical material. FORMA artwork has [separate provenance](docs/brand/BRAND-GUIDELINES.md). See [NOTICE](NOTICE), [asset credits](ATTRIBUTION.md), [third-party licences](THIRD-PARTY-LICENSES.txt) and [disclaimer](DISCLAIMER.md).
