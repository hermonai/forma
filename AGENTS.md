# FORMA: instructions for agents

FORMA: clean-room Rust parametric CAD. Hard rules and skill router. Humans: CONTRIBUTING.md.

## Start here
Work: ROADMAP.md, CONTRIBUTING.md ("Where help is wanted most"), `help wanted`, `good first issue`, `needs-triage`. Architecture: `docs/architecture.md`.

## Hard rules (what enforces each)
- Title-bar items, new modes, non-kit UI, gamed checks: never accepted; ask the owner first: `.agents/skills/forma-contributing/SKILL.md`.
- Platform integrations need maintainer approval: `.agents/skills/forma-packaging/SKILL.md`.
- Never copy other products' code, icons, text or templates; never drive or take data from commercial CAD. `.agents/skills/forma-ground-rules/SKILL.md`.
- No GPL/LGPL/AGPL code, not even reading it (OpenCASCADE, FreeCAD, SolveSpace, CadQuery, LibreCAD, QCAD): `cargo xtask licences --check`.
- Original/openly licensed assets only, with ATTRIBUTION.md rows; read `assets/AGENTS.md` before icon work: `cargo xtask assets`, `cargo xtask icons`.
- Never crash: no unwrap/expect/panic/unsafe outside tests; errors use `Result`; input is hostile: clippy `-D warnings`, `hostile_params_never_panic`.
- Model decisions (operations, bodies, face/edge picks and names, depths, nearness) use exact geometry; meshes only for display, export, previews, mesh bodies (`xtask/mesh-decisions/` only shrinks): `cargo xtask mesh-decisions`.
- Everything is a command; programmatic calls never open dialogs: `.agents/skills/forma-commands/SKILL.md`.
- All geometry maths goes in `solidcore/`, from every crate; feature crates keep only choices: `.agents/skills/forma-layers/SKILL.md`.
- Only `crates/kernel` uses truck; solidcore only via the adapter, except `cad-values`, `cad-mesh` and its open maths crates: `cargo xtask layers`/`app-geometry`, `solidcore/docs/layers.md`.
- One outer UI container, one camera path (`navigation::handle`), colours from theme tokens: `cargo xtask ui-containers`.
- Rust-only app code; builds for wasm: `cargo xtask wasm`, `cargo xtask web-offline-test`.
- Product name: FORMA. See `docs/compatibility.md` for inherited formats and aliases.
- Sort message catalogs, `mod` lines and languages: `cargo xtask lists`. No generated-file edits (`docs/features.md`, `THIRD-PARTY-LICENSES.txt`).
- One new file per design-format change in `crates/doc/src/format/pending/`: `scripts/test-format-pending.sh`.
- Commands need I/O schemas (soon required; `crates/engine/src/schema/unconverted.txt` only shrinks): `.agents/skills/forma-commands/SKILL.md`.
- New UI strings go in `assets/locales/pending/<slug>.json`, ATTRIBUTION rows in `attribution/pending/<slug>.md`: `cargo xtask lists`.
- UX defaults change only after a maintainer talk (legacy value, tool options, `Changes a default:`); "fixes" check settings: `.agents/skills/forma-repro-first/SKILL.md`.
- Regression tests in existing area files, never per-bug files (#3226).
- Check open PRs, claim by draft (lowest number wins), one topic, English, newcomer-readable title, own screenshots for visible UI/model changes: `.agents/skills/forma-contributing/SKILL.md`.
- Before pushing: `cargo xtask ci`, which runs what your change needs. `cargo xtask skills` checks router and both skill folders.

## Skills: read the one for your task
Dev: `.agents/skills/` (`.claude/skills` symlink; Windows: Developer Mode, `git config core.symlinks true`). MCP: `skills/`.

| Skill | When |
|---|---|
| `.agents/skills/forma-contributing/SKILL.md` | a feature, a fork, a claim, every PR's rules |
| `.agents/skills/forma-file-pr/SKILL.md` | opening a PR |
| `.agents/skills/forma-babysit-pr/SKILL.md` | after a push: CI, review |
| `.agents/skills/forma-full-stop/SKILL.md` | a change end to end |
| `.agents/skills/forma-takeover/SKILL.md` | finishing someone else's PR |
| `.agents/skills/forma-modernize/SKILL.md` | an old PR |
| `.agents/skills/forma-ground-rules/SKILL.md` | licences, assets, the name |
| `.agents/skills/forma-crash-safety/SKILL.md` | non-test Rust, crashes |
| `.agents/skills/forma-commands/SKILL.md` | a command, a crate boundary |
| `.agents/skills/forma-layers/SKILL.md` | FORMA or solidcore |
| `.agents/skills/forma-kernel-rules/SKILL.md` | geometry, test expectations |
| `.agents/skills/forma-ui/SKILL.md` | a dialog, panel, camera, icon, colour |
| `.agents/skills/forma-shared-controls/SKILL.md` | selection, keys, tool options |
| `.agents/skills/forma-repro-first/SKILL.md` | behaviour, OS, graphics, updater |
| `skills/solidcraft-sheetmetal/SKILL.md` | sheet metal |
| `.agents/skills/forma-ui-text/SKILL.md` | labels, messages, translations |
| `.agents/skills/forma-file-formats/SKILL.md` | design saving, import, export |
| `.agents/skills/forma-preferences/SKILL.md` | a changed default, a new option |
| `.agents/skills/forma-tests/SKILL.md` | writing or running tests |
| `.agents/skills/forma-performance/SKILL.md` | slow work, the window thread, wasm |
| `.agents/skills/forma-packaging/SKILL.md` | releases, installers, packages |
| `.agents/skills/forma-agent-tools/SKILL.md` | running the app, MCP |
| `skills/solidcraft-modeling/SKILL.md` | building a part over MCP |
| `skills/solidcraft-editing/SKILL.md` | changing an existing design |
| `skills/solidcraft-plugins/SKILL.md` | plugins |
| `skills/solidcraft-reporting/SKILL.md` | a bug report |
| `skills/solidcraft-checking/SKILL.md` | checking, porting, designs in git |
| `skills/solidcraft-mechanisms/SKILL.md` | assemblies, joints, motion |
