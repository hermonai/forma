# Building and running

The workspace requires Rust 1.98 or later. Use the pinned Rust 1.99.1 toolchain for reproducible checks. Check
which tools your shell will run with `rustc --version` and `cargo --version`.
If Cargo reports that resolver `3` is invalid, it is too old to read the
workspace manifest. When using rustup on Linux or macOS, check that
`$HOME/.cargo/bin` comes before the system Cargo directory in `PATH`.

For a headless build, run `cargo build --locked --release -p forma-cli`
from the repository root.

```sh
cargo run --release -p forma-studio -- --sample          # desktop app with a sample part
cargo run --release -p forma-cli -- commands      # the command registry
cargo run --release -p forma-cli -- run examples/bracket.json --out bracket.step
cargo run --release -p forma-cli -- snapshot examples/bracket.json --out bracket.png
cargo run --release -p forma-cli -- snapshot part.sc --out preview.png --tool Pin --section z=12
cargo run --release -p forma-cli -- render examples/render-studio.json --out product.png
cargo run --release -p forma-studio -- part.step          # open a STEP file as a new design
cargo run --release -p forma-cli -- eval part.step # measure an imported STEP file
cargo xtask ci                                          # before pushing: runs what your change needs
```

UI artwork changes follow the [icon specification](../crates/look/icons/STYLE_GUIDE.md).
The [included review tool](../crates/look/icons/README.md) discovers new icons and keeps
unaccepted artwork Open; run `cargo xtask icons` to check the collection.

Windows builds: `cargo xwin build --release --target x86_64-pc-windows-msvc -p forma-studio`.


In the browser: `cd apps/forma-web && trunk build --release --public-url ./` (WebGPU, or
WebGL2 with `?webgl`; `?sample` opens the sample part).

The release web build uses Cargo's `web-release` profile (root `Cargo.toml`), which builds most
crates for size so that the WebAssembly file is smaller to download. The geometry, sketch solver
and drawing crates stay built for speed.

To build the documentation, put `mdbook` on `PATH` and run `cargo xtask book`
from the repository root. This command generates the command reference and
screenshots before building the book into `target/book`. A fresh checkout needs
this generation step before `mdbook build docs/book` can read every chapter.

Agents can control the document open in a browser tab through `window.forma.execute(...)`
and `window.forma.request(...)`; see the [browser command API](browser-api.md).

See [CONTRIBUTING](../CONTRIBUTING.md) for the test and review workflow.

## macOS development app

From the repository root, build the desktop, command line and Quick Look targets together. The local packaging script uses the debug binaries, applies an ad-hoc signature and checks both launchers. It accepts a fresh destination ending in `.app` and leaves any existing bundle untouched.

```sh
cargo build --locked -p forma-studio -p forma-cli -p forma-quicklook
bash packaging/macos/dev-app.sh
open target/debug/FORMA.app
```

With a custom `CARGO_TARGET_DIR`, open the bundle in its `debug` directory. Use the [release guide](development/RELEASE.md) for distribution requirements.
