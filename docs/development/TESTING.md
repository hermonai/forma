# Verification

Run checks from the repository root. Keep generated clients and documentation tied to one CLI build.

```sh
cargo fmt --all -- --check
cargo xtask layers
cargo xtask assets
cargo xtask icons
cargo xtask lists
cargo xtask skills
python3 scripts/check-forma-identity.py
cargo test --locked -p xtask
node --test scripts/*/*.test.js
python3 -m unittest discover -s packaging/tests -p '*_test.py'
cargo test --locked -p forma-cli --test integration
cargo test --locked -p forma-doc -p forma-mcp -p forma-sketch --lib
cargo build --locked -p forma-cli
export FORMA_CLI="$PWD/target/debug/forma"
cargo xtask python --cli "$FORMA_CLI"
cargo xtask typescript --cli "$FORMA_CLI"
PYTHONPATH="$PWD/python/src" python3 -m pytest python/tests
(cd typescript && bun install --frozen-lockfile && bun test)
FORMA_DOCS_CLI="$FORMA_CLI" cargo xtask features
FORMA_DOCS_CLI="$FORMA_CLI" cargo xtask book
```

## Compare the fork

Build the original `solidcraft-cli` in a separate worktree at `8e6f263d7b086595e72bc1db0c9b8f4efe366680`, with the same Rust toolchain and platform. Set `UPSTREAM_CLI` to that executable. Use two fresh output directories.

```sh
python3 scripts/verify-fork.py "$UPSTREAM_CLI" target/original-capture
python3 scripts/verify-fork.py "$FORMA_CLI" target/forma-capture --baseline target/original-capture --baseline-cli "$UPSTREAM_CLI"
```

The script runs both programs against the same repository fixtures. It checks registry contracts, MCP discovery and read operations, replays geometry cases, opens legacy designs, produces a snapshot and reopens a native file and STEP export. Check individual case outcomes as well as differences. Two matching failures are still failures. Run both captures with the same renderer. A changed bracket PNG stops the comparison for review. The optional `--baseline-cli` argument adds reverse reads of the new native files and STEP export. With that option, FORMA opens and inserts STEP and IGES exports from each program using both readers, checking the reported producer and Z-up axis. The script also replays the book and regression recipes with both programs, recording the individual results in `recipes.json`. The `passed` field requires a clean run and rebuild on both programs. The `matched` field also covers identical failures. See [measured results](../migration/REGRESSION-REPORT.md).

## Verify modelling advice

In a separate Python environment with pytest and build123d, put the freshly built `forma` on PATH and run the following checks from the repository root. The STEP comparison tool uses build123d only in this external test environment. To cross-check the same expectations against the original CLI, point the name `forma` at that executable in an isolated temporary PATH directory.

```sh
PATH="$PWD/target/debug:$PATH" python3 -m pytest -q skills/forma-checking/scripts/tests
```

The volume checks use independent analytic values or the recorded reference model where stated. The warnings test supplies distinct inspection records for the intermediate and final steps. The end-to-end tests also verify that changing a real parameter changes the volume and restoring it recovers the original measurement.
