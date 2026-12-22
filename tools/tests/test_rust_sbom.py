"""Tests for tools/generate-rust-sbom.py.  Run: python -m unittest discover tools/tests"""
import json
import shutil
import subprocess
import sys
import tempfile
import tomllib
import unittest
from pathlib import Path

TOOLS = Path(__file__).resolve().parent.parent
SCRIPT = TOOLS / "generate-rust-sbom.py"
REPO_ROOT = TOOLS.parent

LOCK = """version = 4

[[package]]
name = "fpm-sample"
version = "0.1.0"

[[package]]
name = "serde"
version = "1.0.230"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"

[[package]]
name = "zeta"
version = "0.2.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210"
"""

MANIFEST = """[workspace]
members = ["crates/*"]

[workspace.package]
version = "0.1.0"
"""


def run(root: Path, output: Path) -> subprocess.CompletedProcess:
    return subprocess.run(
        [sys.executable, str(SCRIPT), "--root", str(root), "--output", str(output)],
        capture_output=True,
        text=True,
    )


class RustSbom(unittest.TestCase):
    def setUp(self):
        self.root = Path(tempfile.mkdtemp())
        (self.root / "rust").mkdir()
        (self.root / "rust" / "Cargo.toml").write_text(MANIFEST, encoding="utf-8")
        (self.root / "rust" / "Cargo.lock").write_text(LOCK, encoding="utf-8")

    def tearDown(self):
        shutil.rmtree(self.root, ignore_errors=True)

    def test_writes_deterministic_cyclonedx(self):
        first = self.root / "out" / "first.cdx.json"
        second = self.root / "out" / "second.cdx.json"
        result = run(self.root, first)
        self.assertEqual(result.returncode, 0, result.stderr)
        self.assertEqual(run(self.root, second).returncode, 0)
        raw = first.read_bytes()
        self.assertEqual(raw, second.read_bytes())
        self.assertFalse(raw.startswith(b"\xef\xbb\xbf"))
        self.assertNotIn(b"\r", raw)
        self.assertTrue(raw.endswith(b"\n"))

        bom = json.loads(raw)
        self.assertEqual(bom["bomFormat"], "CycloneDX")
        self.assertEqual(bom["specVersion"], "1.5")
        self.assertRegex(bom["serialNumber"], r"^urn:uuid:[0-9a-f-]{36}$")
        self.assertNotIn("timestamp", bom["metadata"])
        self.assertEqual(bom["metadata"]["component"]["version"], "0.1.0")
        names = [(c["name"], c["version"]) for c in bom["components"]]
        self.assertEqual(
            names, [("fpm-sample", "0.1.0"), ("serde", "1.0.230"), ("zeta", "0.2.0")]
        )
        by_name = {c["name"]: c for c in bom["components"]}
        self.assertNotIn("hashes", by_name["fpm-sample"])
        self.assertEqual(by_name["serde"]["purl"], "pkg:cargo/serde@1.0.230")
        self.assertEqual(by_name["serde"]["hashes"][0]["alg"], "SHA-256")
        self.assertEqual(
            by_name["serde"]["hashes"][0]["content"],
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        )
        self.assertEqual(by_name["zeta"]["type"], "library")

    def test_changed_lock_changes_serial(self):
        first = self.root / "out" / "first.cdx.json"
        second = self.root / "out" / "second.cdx.json"
        self.assertEqual(run(self.root, first).returncode, 0)
        lock = self.root / "rust" / "Cargo.lock"
        lock.write_text(LOCK.replace("0.2.0", "0.2.1"), encoding="utf-8")
        self.assertEqual(run(self.root, second).returncode, 0)
        first_bom = json.loads(first.read_bytes())
        second_bom = json.loads(second.read_bytes())
        self.assertNotEqual(first_bom["serialNumber"], second_bom["serialNumber"])

    def test_missing_lock_fails(self):
        (self.root / "rust" / "Cargo.lock").unlink()
        result = run(self.root, self.root / "out" / "sbom.cdx.json")
        self.assertEqual(result.returncode, 1)
        self.assertIn("Cargo.lock", result.stderr)

    def test_repository_lock_is_fully_listed(self):
        output = self.root / "out" / "repo.cdx.json"
        result = run(REPO_ROOT, output)
        self.assertEqual(result.returncode, 0, result.stderr)
        lock = tomllib.loads((REPO_ROOT / "rust" / "Cargo.lock").read_text(encoding="utf-8"))
        bom = json.loads(output.read_bytes())
        self.assertEqual(len(bom["components"]), len(lock["package"]))
        self.assertGreater(len(bom["components"]), 100)
        self.assertIn("fpm-golden", {c["name"] for c in bom["components"]})


if __name__ == "__main__":
    unittest.main()
