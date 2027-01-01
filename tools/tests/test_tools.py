# SPDX-License-Identifier: GPL-3.0-or-later
"""Smoke tests against a real checkout: FPM_REPO=<path> python -m unittest."""
import os, pathlib, shutil, subprocess, sys, tempfile, unittest
import xml.dom.minidom

TOOLS = pathlib.Path(__file__).resolve().parents[1]
REPO = pathlib.Path(os.environ.get("FPM_REPO", "."))

def run(name, *args):
    return subprocess.run([sys.executable, "-I", str(TOOLS / name), *map(str, args)],
                          capture_output=True, text=True)

class ToolTests(unittest.TestCase):
    def test_icons_are_valid_svg(self):
        with tempfile.TemporaryDirectory() as out:
            self.assertEqual(run("xaml-icons-to-svg.py", "--repo", REPO, "--out", out).returncode, 0)
            files = list(pathlib.Path(out).rglob("*.svg"))
            self.assertGreater(len(files), 200)
            for f in files:
                xml.dom.minidom.parse(str(f))

    def test_tokens_converge(self):
        with tempfile.TemporaryDirectory() as tmp:
            for rel in ("data/design", "app/src/PCManager/Styles"):
                shutil.copytree(REPO / rel, pathlib.Path(tmp) / rel)
            run("xaml-theme-to-tokens.py", "--repo", tmp)
            self.assertEqual(run("xaml-theme-to-tokens.py", "--repo", tmp, "--check").returncode, 0)

    def test_parity_missing_repo_fails(self):
        with tempfile.TemporaryDirectory() as tmp:
            r = run("ui-parity.py", "--repo", tmp, "--out", pathlib.Path(tmp) / "o.md")
            self.assertNotEqual(r.returncode, 0)

if __name__ == "__main__":
    unittest.main()
