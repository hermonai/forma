# FORMA as an engine of Wish Pro

Wish Pro is an application in which a person and an assistant work on a design together. It starts
the programs that do the modelling, its engines, and drives each through the same small contract,
WNP/1. FORMA answers that contract itself, straight from its [command registry](architecture.md):

```sh
WISH_ENGINE_TOKEN=<token> forma wish --socket <path> [--run-dir <folder>] [--in <design>] [--allow-path <folder>]...
```

Wish Pro runs this; there is no reason to run it by hand but to try it. One process serves one
design, with no window. macOS and Linux only: the contract uses a Unix socket.

The code is `crates/wnp`. `forma_wnp::Engine` takes an op and its arguments and gives back a value.
It knows no transport, so it also runs in a web page. `forma_wnp::serve` puts it on the socket.

## The connection

A message is four bytes, the length as a big-endian number, and then that much UTF-8 JSON, at most
64 MiB. A request is `{"id": 1, "op": "state.inspect", "args": {…}}`. The answer has the same `id`
and either `ok: true` with `result: {value, class, revision, elapsedMs, undo}`, where `undo` is the
label of the undo step the request made, if it made one, or `ok: false` with
`error: {code, message, details}`. A
`WNP_…` code is the contract's and a `FORMA_…` code is FORMA's.

The first message must be `hello` with the token from `WISH_ENGINE_TOKEN`; without it the connection
is closed. The socket is readable and writable for its owner only. Requests are answered one after
another, in the order they arrive, because there is one design. After `events.subscribe` a
connection also gets `state/delta` events: the new revision, and what was added, changed or removed.

## What can be asked

| Ops | What they do |
|---|---|
| `catalog.search`, `catalog.describe`, `catalog.stats` | Find a command and its parameters, as `find_commands` of the [MCP server](mcp.md) does |
| `ops.call` | Runs one command: `{idname: "solid.box", props: {…}}` |
| `exec.run` | Runs a JSON list of `{command, params}` as one undo step: all of them, or none |
| `state.inspect`, `state.get`, `state.set`, `data.list` | The design in short, and one value by its path |
| `measure.describe`, `measure.run` | The exact size, volume, area and mass of the design or of named bodies |
| `limits.check` | Which limits the design keeps, each with its value and margin |
| `controls.describe`, `controls.run`, `controls.set` | The buttons and fields Wish Pro shows for what is selected |
| `view.open`, `view.frame`, `view.input`, `view.list`, `view.close` | A camera, pictures from it, and orbit, pan, zoom and picking |
| `lifecycle.info`, `checkpoint`, `restore`, `open`, `save`, `save_as`, `quit` | The design's file, and ways back |
| `policy.classify` | What a request would do, before it is made |

### Paths

`design`, `parameters`, `bodies`, `features` and `selection` are the roots, and a name goes in
brackets: `parameters["Width"].expression`, `bodies["Bracket"].size`,
`features["Hole1"].suppressed`. Setting `parameters["Width"].expression` adds the parameter when it
is not there.

### What a request may do

Each request has a class: `observe`, `present` (what is shown, not the design), `lifecycle`,
`mutate`, `execute` or `destructive`. It comes from the command's own effect in the registry. A
script has the class of its most far-reaching step. Wish Pro decides from the class whether to ask the
person first.

Each request that changes the design is one undo step, and a request that fails leaves the design as
it was. Before a request puts another design in the place of one with unsaved changes, that one is
kept as a checkpoint, and the answer names it.

## Measurements and limits

A figure comes from the exact geometry, through `inspect.measure`. Every answer names what it was
taken on: `digest`, a SHA-256 of the design as FORMA writes it, the revision, and the version and
commit of FORMA.

```json
{"op": "limits.check", "args": {"limits": [
  {"id": "w", "quantity": "size.x", "max": 60},
  {"id": "m", "quantity": "mass", "of": "Bracket", "max": 0.1, "unit": "kg"}
]}}
```

The verdict is FORMA's own acceptance check (`forma.requirements/1`). A limit is `met`,
`missed`, or `unknown` when its quantity could not be measured, for example because the design has an
error; the reason is given and no value is made up. `margin` is negative when the limit is missed. A unit
that can't be converted is refused. Strength, stiffness and whether a part can be made are not measured,
and `measure.describe` says so.

## In a web page

`apps/forma-wish` is the same engine as WebAssembly, without a window. Wish Pro's page runs it in a worker
(`worker.js`) and sends requests as messages instead of frames: `{run, last}` once, the folder for
checkpoints and the file that always holds the design as it is, and then
`{request, files}` for each request, with the files it reads. The reply is `{answer, events, files}`, with the files
the request wrote. Pictures come from the CPU rasterizer. There is no token, because only the page that made the
worker can reach it.

```sh
cargo build -p forma-wish --profile web-release --target wasm32-unknown-unknown
```

## Files

`--run-dir` takes the checkpoints (`checkpoints/checkpoint-000.json`) and the pictures. A checkpoint is a
FORMA design, which another `forma wish` opens with `lifecycle.open`: this is how Wish Pro builds
alternatives to a design without touching it. With `--allow-path`, files outside the folders given, the run
folder and the folders of designs that were opened are refused.
