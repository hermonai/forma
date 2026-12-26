# FORMA release notes

## Unreleased source preview

- Checks individual bodies, materials, density and reserved spaces during engineering review.
- Explores parameter grids and refines a passing boundary from measurements. A [local report](docs/engineering-studies.md#6-compare-competing-objectives) compares eligible choices across several objectives.
- Adds `check_requirements` and `forma inspect --requirements` for measurable design limits.
- Compares candidate parameters with a saved baseline using the [study runner](docs/engineering-studies.md).
- Publishes FORMA resource URIs and guide names. Earlier bookmarks and skill names still resolve.
- Points Studio to the FORMA guide and repository. Private ticket reporting requires an explicitly configured server.

The source preview retains version 0.69.0. That version identifies inherited engineering interfaces. No FORMA release has been published by this work.

- Adds an independent FORMA mark, wordmark, Studio colours, interface glyphs, platform icons and web loading screen.
- Introduces `forma`, `forma-studio`, the `forma-*` workspace packages and `FORMA_*` configuration. Existing designs keep their original extensions and readers.
- Adds the revision-checked `forma://review` MCP resource alongside existing tools and resources.
- Provides local Python and TypeScript bindings, updated packaging and separate application identifiers. Optional usage statistics are disabled in the default desktop and browser builds.

Read the [migration notes](docs/migration/REBRANDING-MIGRATION.md) before updating automation. See the [regression report](docs/migration/REGRESSION-REPORT.md) for outstanding verification, including the inherited tapered-fillet measurement discrepancy.
