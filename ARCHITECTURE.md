# FORMA architecture

A design has a feature history, parameters, geometry and a revision. Studio, the browser and the CLI use the same modelling commands. FORMA Agent can inspect the model, propose edits and test a brief against the resulting geometry. A client controls which writes it permits.

```mermaid
flowchart TD
    U[Designer] --> S[FORMA Studio]
    U --> W[Browser]
    U --> C[CLI]
    A[Agent client] --> M[FORMA Agent · MCP]
    M -->|authenticated control| S
    M -->|headless| H[Session]
    S --> H
    W --> H
    C --> H
    H --> R[Command registry and validation]
    R --> D[Document and feature history]
    D --> K[Sketch solver and geometry kernel]
    K --> I[Measurements and rebuild diagnostics]
    I --> V[Requirements evaluator]
    V --> C
    V --> M
    C -->|measured trial| T[Study runner]
    T -->|bounded parameter proposal| C
    T --> P[Trade-offs and offline report]
    D --> F[Native files and exchange]
```

## Follow one change

1. A user changes the bracket width. The CLI can supply the same expression with `--param 'width=59.95 mm'`. The [engine](crates/engine/src/cmd) resolves commands and checks their arguments.
2. The [document](crates/doc) records parameters and ordered features. The [sketch solver](crates/sketch) and [kernel adapter](crates/kernel) rebuild dependent geometry. A failed reference stays visible in the timeline.
3. [Inspection](crates/engine/src/cmd/inspect.rs) returns measurements for the resulting bodies. [The evaluator](crates/mcp/src/requirements.rs) compares them with the [brief](examples/engineering/bracket-limits.json). An MCP request checks the document identity and revision on both sides of the measurement.
4. A reviewer can inspect the [alternatives](examples/engineering/bracket-variants.json) before saving a change. The [study runner](scripts/forma-study.py) opens each candidate independently. A grid enumerates combinations. An adaptive search narrows one pass/fail interval. Only passing designs compete on the requested objectives. A recommended value never overwrites the source.

## Component boundaries

| Area | Responsibility | Entry point |
| --- | --- | --- |
| Studio and web | Input, preferences, GPU viewport and host services | [Studio](apps/forma-studio) · [Web](apps/forma-web) · [UI](crates/ui-egui) |
| Automation | Headless builds, parameters, batch execution and reports | [CLI](apps/forma-cli) · [Python](python) · [TypeScript](typescript) |
| Agent | Discovery, guided modelling, permission-aware execution and evidence | [MCP](crates/mcp) · [Guides](skills) · [Agent architecture](docs/architecture/AGENT-ARCHITECTURE.md) |
| Engineering | Command schemas, feature evaluation, assemblies, drawings and measurements | [Engine](crates/engine) · [Core](docs/architecture/ENGINEERING-CORE.md) |
| Data | Native documents, linked files, imports, exports and recovery | [I/O](crates/io) · [Exchange](crates/exchange) · [Data architecture](docs/architecture/DATA-ARCHITECTURE.md) |
| Verification | Reference cases, compatibility, package checks and documentation | [Build tools](xtask) · [Testing](docs/development/TESTING.md) |

[Dependency rules](docs/architecture.md) · [Interface map](docs/architecture/OVERVIEW.md) · [Integration boundaries](docs/architecture/INTEGRATION-ARCHITECTURE.md) · [Engineering studies](docs/engineering-studies.md)
