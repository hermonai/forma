# Getting started

FORMA runs on your desktop (Windows, macOS and Linux) or in a web browser. Designs are saved
as `.sc` files.

## Desktop

Build the [source preview](https://github.com/hermonai/forma/blob/main/docs/building.md) and launch `cargo run --locked -p forma-studio -- --sample`. Omit `-- --sample` for the start page.

### The start page

FORMA opens on the start page; the house at the top left brings it back.

**1** A new design in millimetres (or inches, beside it) · **2** Open a saved design ·
**3** Import a STEP, IGES or mesh file as a new design · **4** Designs you opened recently ·
**5** Samples to explore · **6** The File menu: save, export, preferences, shortcuts

A sample opens as an ordinary design you can change; a click on its tile is enough.
![The sample plate in FORMA Studio](../generated/sample-plate.png)

From there, [A tour of the window](ui-tour.md) shows what's where, and
[Sketching step by step](sketching.md#step-by-step) starts a part of your own.

### Building it yourself

To build FORMA from source, install
[rustup](https://rustup.rs/), which installs the Rust version the repository pins
(`rust-toolchain.toml`, 1.100.1) the first time you run `cargo` in it:

```sh
git clone https://github.com/hermonai/forma && cd forma
cargo run --release -p forma-studio -- --sample   # opens with a sample part
```

`forma-studio part.step` opens a STEP, IGES, 3MF, STL or OBJ file as a new design, and
`forma-studio design.sc` opens a saved design. Windows builds cross-compile from Linux with
`cargo xwin build --release --target x86_64-pc-windows-msvc -p forma-studio`.

From the repository root run `cargo build --locked -p forma-studio -p forma-cli`. The binaries land in `target/debug`. See [Installing and hosting](install-reference.md) for platform notes.

## Web

Install Trunk and the Rust target `wasm32-unknown-unknown`. Run `trunk serve` in `apps/forma-web` and use the address it prints. Save a copy to disk before clearing site data.

## CLI

`forma` runs the same commands without a window:

```sh
cargo run --release -p forma-cli -- commands                       # every command, as JSON
cargo run --release -p forma-cli -- run examples/bracket.json --out bracket.step
cargo run --release -p forma-cli -- eval examples/bracket.json     # volume, area, faces…
cargo run --release -p forma-cli -- snapshot examples/bracket.json --out bracket.png
cargo run --release -p forma-cli -- exec solid.box '{"length": 20, "width": 10, "height": 5}'
cargo run --release -p forma-cli -- run mechanism.json --in arm.sc  # with a motion.export_animation step: a GIF
```

A script is a list of commands:

```json
{"commands": [
  {"command": "sketch.create", "params": {"plane": "XY"}},
  {"command": "sketch.rectangle.two_point", "params": {"p0": [0, 0], "p1": [40, 30]}},
  {"command": "sketch.finish", "params": {}},
  {"command": "solid.extrude", "params": {"distance": 20}},
  {"command": "solid.fillet", "params": {"edges": [[0, 0, 10]], "radius": 3}}
]}
```

![The bracket example, rendered by forma snapshot](../generated/bracket.png)

Units are millimetres and degrees unless an expression says otherwise (`"1 in"`, `"30 deg"`),
and Z is up.

The [command-line reference](cli-reference.md) covers pictures with `snapshot`, exit status,
mesh quality, setting parameters for a run, timings, and turning a design into a script.
