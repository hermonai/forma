#!/usr/bin/env bash
# Assemble a local, ad-hoc signed app from existing debug binaries. No installer or upload.
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"
. "$HERE/../env.sh"

BIN="$CARGO_TARGET_DIR/debug"
APP="${1:-$BIN/FORMA.app}"
if [[ "$(uname -s)" != Darwin || "$APP" != *.app ]]; then
  echo "Run on macOS and use a destination ending in .app." >&2
  exit 2
fi
if [[ -e "$APP" || -L "$APP" ]]; then
  echo "Choose a fresh destination. $APP already exists." >&2
  exit 1
fi
for name in forma-studio forma-cli-bundle forma-thumbnail-extension forma-preview-extension; do
  if [[ ! -x "$BIN/$name" ]]; then
    echo "Missing $BIN/$name. Build forma-studio, forma-cli and forma-quicklook first." >&2
    exit 1
  fi
done

WORK="$(mktemp -d "$(dirname "$APP")/.forma-build.XXXXXX")"
trap 'rm -rf "$WORK"' EXIT
CONTENTS="$WORK/FORMA.app/Contents"
TEMPLATES="$ROOT/assets/platforms/macos"
write_plist() {
  sed -e "s/@VERSION@/$VERSION/g" -e "s/@SHORT_VERSION@/${VERSION%%-*}/g" "$1" > "$2"
  plutil -lint "$2"
}
mkdir -p "$CONTENTS/MacOS" "$CONTENTS/Resources/Licenses"
write_plist "$TEMPLATES/Info.plist.in" "$CONTENTS/Info.plist"
EXE="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$CONTENTS/Info.plist")"
[[ "$EXE" == FORMA-Studio ]]
cp "$BIN/forma-studio" "$CONTENTS/MacOS/$EXE"
cp "$BIN/forma-cli-bundle" "$CONTENTS/MacOS/forma"
cp "$ROOT/assets/icons/app/macos/exports/Assets.car" "$CONTENTS/Resources/"
cp "$ROOT/assets/icons/app/macos/exports/icon.icns" "$CONTENTS/Resources/FORMA.icns"
for kind in part:Part assembly:Assembly drawing:Drawing drawing-template:DrawingTemplate; do
  cp "$ROOT/assets/icons/documents/macos/exports/${kind%%:*}.icns" "$CONTENTS/Resources/${kind#*:}.icns"
done
copy_docs "$CONTENTS/Resources/Licenses"
codesign --force --sign - --timestamp=none --identifier ai.hermon.forma.cli "$CONTENTS/MacOS/forma"
for name in Thumbnail Preview; do
  ext="$CONTENTS/PlugIns/FORMA$name.appex"
  mkdir -p "$ext/Contents/MacOS"
  write_plist "$TEMPLATES/${name}Extension.Info.plist.in" "$ext/Contents/Info.plist"
  helper="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleExecutable' "$ext/Contents/Info.plist")"
  cp "$BIN/$helper" "$ext/Contents/MacOS/"
  codesign --force --sign - --timestamp=none --entitlements "$HERE/quicklook-entitlements.plist" "$ext"
done
codesign --force --sign - --timestamp=none "$WORK/FORMA.app"
codesign --verify --strict --deep "$WORK/FORMA.app"
"$CONTENTS/MacOS/$EXE" --version
"$CONTENTS/MacOS/forma" version
mv "$WORK/FORMA.app" "$APP"
printf 'Local development bundle at %s\n' "$APP"
