# Build from a checkout

Follow [Building and running](../building.md) for platform dependencies. Use the repository toolchain and lockfile. From the root, build a debug checkout with `cargo build --locked -p forma-cli -p forma-studio`. Run `target/debug/forma version` before generating bindings. On Windows use the corresponding `.exe`.

For the web host, install `wasm32-unknown-unknown` with rustup and run `trunk build` inside `apps/forma-web`. Serve `dist/web` through a local HTTP server so the browser can fetch modules and fonts. Use `trunk serve` for development.

[Testing](TESTING.md) · [Contributing](CONTRIBUTING.md) · [Release checks](RELEASE.md)
