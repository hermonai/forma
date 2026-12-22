# FORMA fork baseline

On 22 December 2026 the clean local main and the only GitHub branch of hermonai/forma both pointed to `8e6f263d7b086595e72bc1db0c9b8f4efe366680` (workspace 0.69.0). Fetching tangency-labs/solidcraft main at `58867c0a6d9f6a5b3afc9818d54d54791debbfe8` and running `git merge-base` returned exactly the fork commit. Those 175 later commits and the newer upstream tags are outside this comparison. No local edits or other local branches preceded the fork work.

## Inventory before implementation

Of 20,401 tracked paths, a case-insensitive text scan of files up to 16 MB found 87,563 SolidCraft or Solid Core matches across 7,206 files. The workspace includes 73 package manifests under apps, crates and xtask. Its separate solidcore and vendor trees retain independent provenance. The 713 docs paths include an mdBook and generated registry. The initial feature table has 1,004 distinct command IDs, 45 marked planned. The generated [comparison](UPSTREAM-CAPABILITY-PARITY.md) separates registration from execution.

| Boundary | Decision |
|---|---|
| Desktop, CLI, headless control, MCP, WebAssembly, Quick Look | Give installed applications independent names. Keep engine commands, transport schemas and the desktop control protocol. |
| Rust packages and build tools | Migrate first-party workspace package names and consumers together. Retain third-party packages and the independent kernel. |
| Data and interoperability | Preserve .sc writes, .solidcraft reads, version markers, exchange formats, plugin ABI and resource URIs. Never bulk-edit design fixtures. |
| UI and assets | Replace app art, promotional material and all 632 SVG masters in the interface collection with original geometry. Keep command assignments. Keep role-based colour and accessibility controls. |
| Documentation | Publish a source-first entry page, local build path and agent walkthrough. Keep original engineering notes, historical authors, licences and references. |
| Verification | Build the original checkout separately. Compare registry, CLI, sample geometry, document round trips and protocol responses. Record untested surfaces explicitly. |

The [reference inventory](REFERENCE-INVENTORY.tsv) lists baseline text matches by path. The original repository remains accessible through the fork commit, including past review decisions and separately licensed artwork. Development happens on feature/forma-complete-rebranding.
