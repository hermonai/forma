# One document, several ways to work

A dimension changed in Studio and a dimension changed through MCP reach the same command dispatcher. The document carries the parameter and feature history. A rebuild evaluates dependencies, produces geometry and returns errors at the affected features. A viewport, measurement or export then reads that result.

| Responsibility | Entry points |
| --- | --- |
| Native services, browser storage, command-line sessions | [apps](../../apps) |
| Panels, input, viewport and application state | [ui-egui](../../crates/ui-egui), [viewport](../../crates/viewport), [engine-app](../../crates/engine-app) |
| Registry, validation and dispatch | [engine](../../crates/engine) |
| Editable state, solving and geometry | [doc](../../crates/doc), [sketch](../../crates/sketch), [kernel](../../crates/kernel) |
| Files, exchange, rendering | [io](../../crates/io), [exchange](../../crates/exchange), [render](../../crates/render) |
| Requirements and alternatives | [Evaluator](../../crates/mcp/src/requirements.rs) · [Study runner](../../scripts/forma-study.py) · [Example](../engineering-studies.md) |
| External agents | [mcp](../../crates/mcp), [Python](../../python), [TypeScript](../../typescript) |

Use `cargo xtask layers` to check dependency boundaries. Keep platform details in the hosts and avoid introducing a second geometry implementation for a client.

[Core](ENGINEERING-CORE.md) · [Data](DATA-ARCHITECTURE.md) · [Integrations](INTEGRATION-ARCHITECTURE.md) · [Agent](AGENT-ARCHITECTURE.md)
