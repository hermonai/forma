# Backward compatibility report

## Native files

The [reader and format notes](../compatibility.md) cover detection by content and extension. The current writer continues to save `.sc`. The older `.solidcraft` suffix, container markers, drawing tags, export stamps, 3MF face-tag namespace and STEP reader identifiers remain intact. A future `.forma` extension requires its own specification, reader rollout and migration tests.

Both builds read all twelve legacy fixtures. Ten rebuilt without timeline errors. The older `naming-split-pieces.solidcraft` fixture reported three unresolved feature references and `split-body-pieces.solidcraft` reported two. The original and current reader reported the same errors. Open a separate copy and review references before reselecting faces or edges. The comparison uses `--allow-errors` so an open file cannot be confused with a clean rebuild.

Both programs saved the bracket. Each program could reopen the other's `.sc` output. The standalone and bundled CLI returned matching body, parameter and sketch reports. STEP retained measured geometry in this example. Native history is not part of the STEP compatibility claim.

### STEP and IGES orientation

FORMA recognizes both `SolidCraft` and `FORMA` as Z-up producers. The original bracket and its new equivalent were exported by their respective executables, then opened and inserted using both `solidcraft` and `cadmpeg`. All 16 combinations returned the expected producer and Z-up axis. This checks the orientation hint that drives the import dialog. It does not certify arbitrary third-party assemblies or IGES surface fidelity.

### Identity inside a file

The numbered object conversion, reconstructed mesh roles and paper text source runs keep their original versioned identifiers. Changing one of these strings can detach a feature from its target even if the original file still opens. The sheet-rule pack, DXF profile, weld QA and panel-layout format tags remain stable, as do built-in library and panel IDs. The plugin approval record retains its original versioned input. Settings and saved approvals are still isolated by installation.

## Current FORMA names

Use the `forma://` prefix for resource reads, subscriptions and templates, and `forma-` for bundled guide names. Discovery lists the FORMA spellings. The server also accepts earlier resource and guide names. For STEP and IGES, select `forma` or `cadmpeg`. The native parser still accepts the earlier selector. Clients that validate against the current advertised enum should send `forma`.

The shipped title-bar actions open the guide and repository. Their persisted visibility keys remain `show_donate_button` and `show_discord_button` so existing policy and preferences keep their effect.

## Automation at the original comparison point

- `forma`, `forma-cli` and the source-build compatibility executable `solidcraft-cli` returned version 0.69.0. Migrate installed scripts to `forma`. A system package may install only the primary launcher.
- The MCP implementation announces `forma` with title FORMA Agent. All previous tool names, templates, prompt names and fixed resource URIs were retained. The same session also exposes [revision-aware review](../architecture/AGENT-ARCHITECTURE.md).
- New environment keys take precedence in the shared Rust resolver. External packaging scripts, client discovery and OS settings can require explicit migration. Configure `FORMA_CLI` for generated clients.
- Both Python import names and the public session class were checked in a clean environment. Private submodule imports, native downstream Rust dependencies and an already published TypeScript package are outside that guarantee.

## Plugins and integrations

Both CLIs ran the sample command package on the native host and passed importer, exporter, fixture isolation and grant tests. Rebuild source plugins against the matching host and test the original manifest under the [runtime rules](../plugin-runtime.md). Third-party binary loading, embedded UI, permission prompts and remote vendor services are unverified. Keep existing plugin installations until the required workflows have been checked.

[Capabilities](UPSTREAM-CAPABILITY-PARITY.md) · [Reproduction instructions](../development/TESTING.md)
