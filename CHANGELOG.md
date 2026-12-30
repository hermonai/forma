# FORMA release notes

## Unreleased source preview

The workspace now tracks upstream 0.78.0. The [build guide](docs/building.md) covers the Rust toolchain. Existing FORMA scripts can continue to use `forma`, `forma-studio` and `forma inspect --requirements`.

- Opens Creo parts and assemblies and reads STEP XML files. See the [command catalog](docs/features.md) for import options.
- Supports subscribing to individual MCP command and skill resources. [Python clients](docs/python-api.md) can pin the CLI to their package version.
- Adds `--fail-on-missing-fonts` and `--fail-on-warnings` to `forma inspect` for automated checks.


- Checks individual bodies, materials, density and reserved spaces during engineering review.
- Explores parameter grids and refines a passing boundary from measurements. A [local report](docs/engineering-studies.md#6-compare-competing-objectives) compares eligible choices across several objectives.
- Adds `check_requirements` and `forma inspect --requirements` for measurable design limits.
- Compares candidate parameters with a saved baseline using the [study runner](docs/engineering-studies.md).
- Publishes FORMA resource URIs and guide names. Earlier bookmarks and skill names still resolve.
- Points Studio to the FORMA guide and repository. Private ticket reporting requires an explicitly configured server.

- Adds an independent FORMA mark, wordmark, Studio colours, interface glyphs, platform icons and web loading screen.
- Introduces `forma`, `forma-studio`, the `forma-*` workspace packages and `FORMA_*` configuration. Existing designs keep their original extensions and readers.
- Adds the revision-checked `forma://review` MCP resource alongside existing tools and resources.
- Provides local Python and TypeScript bindings, updated packaging and separate application identifiers. Optional usage statistics are disabled in the default desktop and browser builds.

Read the [migration notes](docs/migration/REBRANDING-MIGRATION.md) before updating automation. See the [regression report](docs/migration/REGRESSION-REPORT.md) for outstanding verification, including the inherited tapered-fillet measurement discrepancy.
