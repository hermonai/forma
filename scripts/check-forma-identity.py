#!/usr/bin/env python3
"""Keep FORMA product copy independent of historical identifiers and links."""
from pathlib import Path
import re
import sys


ROOT = Path(__file__).resolve().parents[1]
SURFACES = (
    "README.md", "AGENTS.md", "ARCHITECTURE.md", "ROADMAP.md", "CONTRIBUTING.md",
    "apps/forma-web/index.html", "apps/forma-web/manifest.webmanifest",
    "python/README.md", "typescript/README.md", "apps/*/README.md", "crates/*/README.md", "skills/README.md", "skills/*/SKILL.md",
    "docs/architecture.md", "docs/design/*architecture*.md", "docs/book/src/dev/architecture.md",
    "docs/browser-api.md", "docs/design/kernel-layer.md", "docs/design/scripting.md",
    "crates/ui-kit/plugin-ui/*", "docs/architecture/**/*.md", "docs/product/**/*.md",
    "docs/brand/**/*.md", "docs/layers.md", "docs/layers/*.svg", "docs/building.md",
    "docs/book/src/guide/**/*.md", "docs/mcp.md", "docs/engineering-studies.md",
    "scripts/forma-study.html", "docs/agent-chat.md", "docs/problem-reports.md", "docs/releasing.md", "docs/features.md", "docs/python-api.md", "assets/branding/**/*.svg",
    "assets/icons/documents/source/*.svg", "assets/icons/documents/README.md",
    "assets/locales/*.json", "assets/locales/pending/*.json", "crates/ui-text/locales/**/*.json",
)
# Literal data formats in documentation must remain usable in existing files.
FORMATS = {
    "docs/book/src/guide/window-reference.md": ("solidcraft-profile/1", "solidcraft-theme/1"),
    "docs/book/src/guide/managed-deployment.md": ("solidcraft-profile/1",),
    "docs/book/src/guide/sheet-metal.md": ("solidcraft-dxf-profile",),
}
OLD_NAME = re.compile(r"solida?craft", re.IGNORECASE)


def main():
    files = {path for pattern in SURFACES for path in ROOT.glob(pattern) if path.is_file()}
    errors = []
    for path in sorted(files):
        name = path.relative_to(ROOT).as_posix()
        if OLD_NAME.search(name):
            errors.append(name)
        for number, line in enumerate(path.read_text(encoding="utf-8").splitlines(), 1):
            for token in FORMATS.get(name, ()):
                line = line.replace(token, "")
            if OLD_NAME.search(line):
                errors.append(f"{name}:{number}")
    if errors:
        print("Review historical product names in public FORMA content:", *errors, sep="\n", file=sys.stderr)
        return 1
    print(f"FORMA identity checked across {len(files)} files")
    return 0


if __name__ == "__main__":
    sys.exit(main())
