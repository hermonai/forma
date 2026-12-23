# FORMA application icons

[The mark](../../branding/logo/forma-mark.svg) defines the symbol. The desktop rasterizer in [app_icon.rs](../../../crates/viewport/src/app_icon.rs) supplies the native window image and CLI exports. Use the platform-specific files here for packaging.

* `macos/source/FORMA.icon` is the Icon Composer project. Export the paired asset catalogue and ICNS together.
* `linux/exports/hicolor` contains the standard sizes for `ai.hermon.forma`. The web manifest and browser tab reuse these PNGs.
* `windows/exports` contains executable and installer icons. Keep the DIB and compressed PNG encodings separate.

Check [resource instructions](../../README.md) and [credits](../../../ATTRIBUTION.md) when changing an export. The FORMA artwork is available under MIT OR Apache-2.0.
