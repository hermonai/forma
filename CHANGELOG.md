# FORMA release notes

## Unreleased source preview

This branch starts from the 0.69.0 SolidCraft workspace. That version identifies inherited engineering interfaces. No FORMA release has been published by this work.

- Adds an independent FORMA mark, wordmark, Studio colours, interface glyphs, platform icons and web loading screen.
- Introduces `forma`, `forma-studio`, the `forma-*` workspace packages and `FORMA_*` configuration. Existing designs keep their original extensions and readers.
- Adds the revision-checked `forma://review` MCP resource alongside existing tools and resources.
- Provides local Python and TypeScript bindings, updated packaging and separate application identifiers. Optional usage statistics are disabled in the default desktop and browser builds.

Read the [migration notes](docs/migration/REBRANDING-MIGRATION.md) before updating automation. See the [regression report](docs/migration/REGRESSION-REPORT.md) for outstanding verification, including the inherited tapered-fillet measurement discrepancy.
