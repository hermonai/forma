# FORMA document icons

The icons a file manager shows for the linked design files: FORMA Part (`.scprt`), Assembly
(`.scasm`), Drawing (`.scdwg`) and Drawing Template (`.scdwgt`). `.sc` designs keep the app icon.

A clipped upper edge and a coloured band carry the FORMA mark. The lower
symbol distinguishes each file even when colour is hard to see.

| Part | Assembly | Drawing | Drawing template |
| --- | --- | --- | --- |
| ![Profile](source/part.svg) | ![Joint](source/assembly.svg) | ![Dimension](source/drawing.svg) | ![Layout](source/drawing-template.svg) |
| Extruded angle | Two members with a shared pin | Dimensioned section | Empty frame with a placement cross |

The operating system displays the same artwork against light and dark backgrounds.

- `source/*.svg`: the masters (64 unit grid).
- `linux/exports/hicolor/<size>/mimetypes/ai.hermon.forma.<kind>.png`: Linux, FreeBSD,
  Nix, the Flatpak and the Snap, named in `assets/platforms/linux/ai.hermon.forma.mime.xml`.
- `windows/exports/<kind>.ico`: the MSI installs them in `icons\` and the file types' ProgIds show them.
- `macos/exports/<kind>.icns`: the app bundle's `Resources`, named in `Info.plist`.

After editing a master, regenerate every export together and commit them with it:

```sh
cargo xtask document-icons
```

## Licence

The FORMA contributors offer the masters and exports under MIT OR Apache-2.0.
See the [per-file inventory](../../../attribution/pending/split-file-type-icons.md).
