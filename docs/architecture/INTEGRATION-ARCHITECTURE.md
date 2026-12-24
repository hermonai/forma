# Client integrations

| Path | Boundary | First check |
| --- | --- | --- |
| `forma mcp --headless` | Private in-process document over stdio | Initialize, list tools and read `forma://design` |
| [Connected MCP](../mcp.md) | Running Studio document over authenticated local control | Confirm the project and revision before edits |
| [Engineering studies](../engineering-studies.md) | Independent evaluations of a native file | Inspect the baseline and compare only passing alternatives |
| [Native control](../control-protocol.md) | Loopback socket, token and permitted file roots | `ui.inspect` and `document.revision` |
| [Python](../python-api.md) and [TypeScript](../../typescript/README.md) | Generated bindings and a compatible CLI | Set `FORMA_CLI` to the matching executable |
| [Plugins](../plugin-runtime.md) | Runtime API, manifest and declared capabilities | Check the API version and permissions before activation |

Use the current executable to generate client bindings. Keep stable command IDs, error structures and opaque resource URIs in requests. A renamed Cargo package does not itself require changing an external protocol.
