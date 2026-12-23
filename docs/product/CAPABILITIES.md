# Engineering tasks

| Goal | Where to start | Useful check |
| --- | --- | --- |
| Define a part | [Features](../book/src/guide/features.md), [parameters](../book/src/guide/parameters.md) | Change a dimension and rebuild |
| Fabricate folded parts | [Sheet metal](../book/src/guide/sheet-metal.md) | Compare folded and flat states |
| Study component motion | [Assemblies](../book/src/guide/assemblies.md) | Check limits, interference and orientation |
| Communicate a design | [Command reference](../features.md), [rendering](../render-workspace.md) | Check drawing scale, references and output file |
| Inspect or automate | [MCP](../mcp.md), [Python](../python-api.md) | Check revision, units, warnings and mass properties |
| Extend the environment | [Plugins](../plugin-runtime.md) | Verify manifest permissions and host version |

Use `forma commands --schemas` for the exact build. Entries carrying a `planned` issue are placeholders. Browser, native and headless modes have distinct file, GPU and process access. The [parity matrix](../migration/UPSTREAM-CAPABILITY-PARITY.md) distinguishes implementation from tested behaviour.
