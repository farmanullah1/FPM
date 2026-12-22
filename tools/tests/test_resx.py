import json, subprocess, sys, tempfile, unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parents[1] / "resx-to-json.py"
XML = '<root><data name="{k}"><value>{v}</value></data></root>'

class ResxToJson(unittest.TestCase):
    def test_converts_and_reports(self):
        d = Path(tempfile.mkdtemp())
        props = d / "app/src/PCManager/Properties"
        props.mkdir(parents=True)
        (props / "Strings.resx").write_text(XML.format(k="Hi", v="Hello"), encoding="utf-8")
        (props / "Strings.ur.resx").write_text(XML.format(k="Hi", v="سلام"), encoding="utf-8")
        r = subprocess.run([sys.executable, str(TOOL), "--repo", str(d), "--out", str(d / "o")],
                           capture_output=True, text=True, encoding="utf-8")
        self.assertEqual(r.returncode, 0, r.stdout + r.stderr)
        self.assertEqual(json.loads((d / "o/ur.json").read_text(encoding="utf-8")), {"Hi": "سلام"})
        self.assertIn("100%", r.stdout)

    def test_bad_repo(self):
        r = subprocess.run([sys.executable, str(TOOL), "--repo", tempfile.mkdtemp()], capture_output=True)
        self.assertEqual(r.returncode, 2)

if __name__ == "__main__":
    unittest.main()
