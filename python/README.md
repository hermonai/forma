> **Source preview.** Build `forma-cli`, then run `cargo xtask python --cli "$PWD/target/debug/forma"` from the repository root. Set `PYTHONPATH="$PWD/python/src"` and `FORMA_CLI="$PWD/target/debug/forma"`. The distribution name is `hermon-forma`, the import name is `forma`, and the optional Python launcher is `forma-python`. Registry examples below apply only after publication.

# FORMA for Python

Drive [FORMA](https://github.com/hermonai/forma) from Python. Every engine command
and every MCP tool is a typed method, generated from the build, and NumPy, SciPy or pandas values
can be passed straight in.

```python
import numpy as np
import forma as sc

with sc.session() as d:
    d.cmd.solid.box(length=60, width=40, height=8, body_name="Plate")
    a = np.linspace(0, 2 * np.pi, 6, endpoint=False)
    for p in np.column_stack([30 + 15 * np.cos(a), 20 + 15 * np.sin(a), np.full(6, 8.0)]):
        d.cmd.solid.hole(position=p, diameter=4)
    report = d.check_requirements(requirements={
        "body_count": {"max": 1},
        "size_z_mm": {"max": 8.01},
        "bodies": [{"name": "Plate", "mass_g": {"max": 26}}],
        "keep_out": [{"name": "Harness", "min_mm": [0, 0, 9], "max_mm": [10, 10, 12]}],
    })
    print(report["bodies"], report["keep_out"])
    print(report["status"], report["checks"])
    print(d.changes())
```

`sc.session()` uses a running session daemon (`forma-session serve`) when there is one, so
several scripts work on one design, and otherwise starts its own headless FORMA. It talks to
`forma mcp --structured`, the same MCP server agents use. Design notes: `docs/python-api.md`.

```sh
pip install hermon-forma
forma-python mcp     # the MCP server over stdio: command "uvx", args ["--from", "hermon-forma", "forma-python", "mcp"]
```

The `forma` command runs `forma` with the same arguments and exit code
(`forma-python --version`).

The package is pure Python and carries no binary. The first run downloads this version's
`forma` for your platform (100 to 250 MB, once) from the GitHub release, checks
it against the release's `SHA256SUMS.txt`, and keeps it in your user cache. An installed
FORMA of the same minor version or newer is used instead, with no second copy: a
`forma` on `PATH`, or the one the app installs beside itself (a small launcher that
runs the app as the CLI, `FORMA --cli`). The places it looks: `/Applications` and `~/Applications` on macOS;
`/usr/bin`, `/usr/local/bin`, `/snap/bin/forma-studio.cli`, `~/.local/bin` (the AppImage's
wrapper) and `~/.nix-profile/bin` on Linux and FreeBSD; `Program Files\FORMA` and
`%LocalAppData%\Programs\FORMA` on Windows. `FORMA_CLI` overrides all of them.
To always run this package's own `forma-cli` version instead of a newer installed one, set
`FORMA_CLI=package` (or `FORMA_CLI=pinned`), pass `cli="pinned"` to `sc.headless()` or
`sc.connect()`, or call `sc.find_cli(pinned=True)` to get its file path (`sc.find_cli()` uses the
default lookup order and returns a bare `FORMA_CLI` command name as set).
Offline: `forma install-cli --from <archive>` puts a
downloaded archive in the cache; `FORMA_NO_DOWNLOAD=1` turns the download off.
`forma install-cli` also copies the CLI to `~/.local/bin` (it never edits `PATH`).

The generated bindings come from `cargo xtask python` and are not committed.
