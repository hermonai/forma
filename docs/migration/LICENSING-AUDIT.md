# Licensing and attribution review

This inventory describes the fork's source and asset changes. Distribution approval, trademark clearance and a complete dependency compliance review remain separate work.

| Material | Treatment and evidence |
| --- | --- |
| Inherited code | Retain upstream commit history, contributors, [MIT](../../LICENSE-MIT), [Apache 2.0](../../LICENSE-APACHE), [NOTICE](../../NOTICE) and [third-party licences](../../THIRD-PARTY-LICENSES.txt). These files are unchanged at the fork point. |
| Historical brand assets | The [SolidCraft brand terms](../../LICENSE-BRAND) remain unmodified. Historical name, examples, compatibility strings, original licence text and links identify their source. They confer no endorsement. |
| FORMA product identity | The F profile, wordmark, social card and app exports were drawn for this fork. Geometry appears in the [SVG masters](../../assets/branding/logo), the [app icon](../../crates/viewport/src/app_icon.rs) and the Studio application bar. The FORMA artwork is offered under MIT OR Apache-2.0. |
| UI illustrations | Replaced 632 SVG masters with independent geometry and retained stable assignments. The [credit inventory](../../ATTRIBUTION.md) and [new entries](../../attribution/pending/forma-identity.md) distinguish new drawings from inherited tools. Original approvals do not carry over. Some commands use mnemonic badges and still need visual review. |
| Platform and document art | New app icons were exported for macOS, Windows and Linux. Existing separately licensed document assets keep their sources. The DMG background derives from the credited blueprint generator. Archived artwork has no production role. |
| Fonts and render assets | Font licence files remain with the fonts. The asset checker verifies 264 encoded render resources against source receipts. Keep those notices with derived packages. |
| Screenshots and sample designs | The Studio sample is captured locally. New guide images are rendered from credited recipes. Historical demonstrations link to the pinned original project. The legacy project corpus remains a compatibility input. |
| Independent components | The `solidcore` and `vendor` trees and third-party notices retain their original licences and authorship. The rebrand does not transfer ownership of those contributions. |

## Before distributing

Inspect the actual package contents on each target, include required notices, verify configured support and signing identities, and review any archived source art separately. The upstream donation and community destinations are credited to their operators. Workshop and ticket integrations still refer to external services. Obtain approval for those destinations before public distribution. A passing asset inventory establishes that each detected file has a credit entry. It does not establish the right to publish every possible bundle.
