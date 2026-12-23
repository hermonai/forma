# Moving to FORMA

This fork uses the [pinned upstream tree](INITIAL-REPOSITORY-ASSESSMENT.md) as its comparison point. The names below apply to a local build. The two workspaces can coexist.

| Earlier interface | FORMA interface | Decision |
| --- | --- | --- |
| Desktop `solidcraft` | `forma-studio` | Native app. On macOS the bundle runs `Contents/MacOS/FORMA-Studio` to keep the CLI separate. |
| `solidcraft-cli` | `forma` | The source build also produces `forma-cli` and `solidcraft-cli` compatibility executables. Check PATH if both products are installed. |
| `solidcraft-web` | `forma-web` | Use a local web server. Browser data belongs to an origin and storage namespace. |
| Browser `window.solidcraft` | `window.forma` | Both names share one active document, permission boundary and request queue. |
| `solidcraft-mcp` | `forma-mcp` | Set the client command to `forma` and pass `mcp`. Existing resource URIs and skill names still work. |
| `solidcraft-*` crates | `forma-*` | [Full package map](UPSTREAM-CAPABILITY-PARITY.md#workspace-map). Rust import names use underscores. Downstream crates must update their manifests. |
| `SOLIDCRAFT_*` | `FORMA_*` | Shared environment lookup checks the new prefix first, including explicit empty values. Verify each external integration separately. |
| Python `import solidcraft` | `import forma` | Build distribution `hermon-forma`. A top-level import shim and the original exception type are available. |
| TypeScript package and JSX runtime | `@hermonai/forma` | Update imports, dependency names and `jsxImportSource` together. |
| Old platform package IDs | `ai.hermon.forma` | Independent settings, app registration and update destinations. |
| `.sc`, `.solidcraft` | Same readers | `.sc` remains the default. No file extension rewrite or bulk conversion. |

## A safe first run

1. Leave the original installation, settings and recovery directory in place. Save a native copy of each open browser design to disk in the old app first.
2. Build from a clean checkout with [these instructions](../building.md). Run `forma version` and check which executable your shell or agent uses.
3. Open a copy. Compare timeline warnings, parameters, component links, units and mass properties with the original. Keep relative paths intact for assemblies.
4. Save to a second file, reopen it, then try an export. Keep the original until the new file has been reviewed. Retain independent backups.
5. Reconnect plugins and clients individually. Configure credentials in the intended host. Avoid transferring session tokens or reusing a control endpoint across products.

## Engineering decisions

The host remains on the inherited 0.69.0 version so the two client generations can be compared directly. The first public version, update infrastructure and ownership of package channels remain undecided. The new F profile and toolbar masters have independent provenance. [Brand rules](../brand/BRAND-GUIDELINES.md) · [File compatibility](BACKWARD-COMPATIBILITY.md) · [Regression results](REGRESSION-REPORT.md)
