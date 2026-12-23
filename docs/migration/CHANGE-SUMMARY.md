# FORMA change summary

Review this work on `feature/forma-complete-rebranding` against [the pinned upstream commit](https://github.com/tangency-labs/solidcraft/commit/8e6f263d7b086595e72bc1db0c9b8f4efe366680). The branch keeps the original ancestry, application version 0.69.0 and default native extension `.sc`. The independent `solidcore` and `vendor` trees and inherited top-level licence and notice files have no changes.

## Review by commit

| Commit | Scope |
| --- | --- |
| `e873cadfdc` | Pin the base and inventory product references. |
| `878da5a9d7` | Introduce the mark, wordmark, app icons, interface artwork and asset credits. |
| `f3e4f89c9a` | Rename Rust packages and app targets, integrate the Studio identity and add revision-aware MCP review. |
| `4a87889f20` | Migrate client libraries, repository tooling, developer instructions and packaging. |
| `28f43126e4` | Preserve object, geometry, layout and exchange identifiers and expose both names of the browser API. |
| `0b03d42594` | Separate GUI and CLI executables across platforms and add a local macOS development bundle. |
| `0d3bc19774` | Add reverse reads and paired checks for manual and regression examples. |
| `9b2b806fef` | Document product usage, engineering boundaries, migration and per-command evidence. |
| `fbd174be1a` | Keep original Linux installations separate and validate installer configuration before a first release. |
| `086b10067f` | Check STEP and IGES producers, preserve legacy identifiers and isolate the STEP profiling test. |

The final documentation update records the measured outcomes and the remaining verification gaps. Public channels, production signing, platform validation and visual review remain open.

## Check the result

- [Run the source preview](../building.md) and [review a model](../product/USER-EXPERIENCE.md).
- [Read the compatibility decisions](BACKWARD-COMPATIBILITY.md) before adopting the fork.
- [Inspect the regression results](REGRESSION-REPORT.md) and [command coverage](UPSTREAM-CAPABILITY-PARITY.md).
- [Review licensing and attribution](LICENSING-AUDIT.md) and [distribution requirements](../development/RELEASE.md).

The following checks use the pinned base even if the remote default branch advances.

```sh
base=8e6f263d7b086595e72bc1db0c9b8f4efe366680
git merge-base --is-ancestor "$base" HEAD
git log --oneline --reverse "$base"..HEAD
git diff --stat "$base"..HEAD
git diff --check "$base"..HEAD
git diff --exit-code "$base"..HEAD -- solidcore vendor 'LICENSE*' NOTICE THIRD-PARTY-LICENSES.txt
```
