"""Keep the desktop and CLI entry points distinct across package formats."""
import plistlib
import re
import unittest
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PACKAGING = ROOT / "packaging"
PLATFORMS = ROOT / "assets/platforms"


class ApplicationNames(unittest.TestCase):
    def test_macos_launchers_do_not_collide_on_case_insensitive_volumes(self):
        info = plistlib.loads((PLATFORMS / "macos/Info.plist.in").read_bytes())
        executable = info["CFBundleExecutable"]
        self.assertNotEqual(executable.casefold(), "forma")
        self.assertEqual(info["CFBundleIdentifier"], "ai.hermon.forma")
        for script in ("package.sh", "mas.sh"):
            text = (PACKAGING / "macos" / script).read_text()
            self.assertIn(f'cp "$WORK/bin/forma-studio" "$APP/Contents/MacOS/{executable}"', text)
            self.assertIn('cp "$WORK/bin/forma-cli-bundle" "$APP/Contents/MacOS/forma"', text)
            self.assertIn("forma-studio", re.search(r"for bin in (.+?); do", text)[1].split())

    def test_linux_installed_commands_match_staged_programs(self):
        stage = (PACKAGING / "linux/package.sh").read_text()
        manifest = (PACKAGING / "linux/nfpm.yaml").read_text()
        commands = set(re.findall(r'\$STAGE/usr/bin/([\w-]+)"', stage))
        self.assertEqual(commands, {"forma-studio", "forma"})
        for field in ("src", "dst"):
            paths = re.findall(rf"{field}: (?:\$\{{STAGE\}})?/usr/bin/([\w-]+)", manifest)
            self.assertEqual(set(paths), commands)
        for desktop in (PLATFORMS / "linux").glob("*.desktop"):
            self.assertEqual(re.search(r"^Exec=(\S+)", desktop.read_text(), re.M)[1], "forma-studio")

    def test_windows_signing_includes_the_installed_executables(self):
        wix = (PLATFORMS / "windows/forma.wxs").read_text()
        config = ET.parse(PACKAGING / "windows/signpath-artifact-configuration.xml")
        paths = {node.get("path") for node in config.iter() if node.tag.endswith("include")}
        for exe in ("forma-studio.exe", "forma.exe"):
            self.assertIn(f'$(var.BinDir)\\{exe}"', wix)
            self.assertIn(exe, paths)


if __name__ == "__main__":
    unittest.main()
