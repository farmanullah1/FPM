"""Tests for tools/repo-audit.py and tools/ignore-check.py.  Run: python -m unittest discover tools/tests"""
import os, shutil, subprocess, sys, tempfile, unittest

TOOLS = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))


def run(cwd, script, *a):
    return subprocess.run([sys.executable, os.path.join(TOOLS, script), *a], cwd=cwd, capture_output=True, text=True)


def git(cwd, *a):
    subprocess.run(["git", "-C", cwd, *a], check=True, capture_output=True)


class Base(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        git(self.d, "init", "-q")
        git(self.d, "config", "core.ignorecase", "true")
        git(self.d, "config", "user.email", "t@t")
        git(self.d, "config", "user.name", "t")

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def write(self, rel, data, mode="w"):
        p = os.path.join(self.d, rel)
        os.makedirs(os.path.dirname(p), exist_ok=True)
        with open(p, mode) as f:
            f.write(data)


class RepoAudit(Base):
    def test_clean_repo_passes(self):
        self.write("README.md", "# x\n")
        git(self.d, "add", "-A")
        self.assertEqual(run(self.d, "repo-audit.py").returncode, 0)

    def test_planted_problems_fail_without_leaking_secret(self):
        token = "ghp_" + "A" * 36
        self.write("app/S.cs", f'class C{{ string k = "{token}"; }}')
        self.write("app/setup.exe", b"MZ", "wb")
        self.write("reference/a.md", "x")
        git(self.d, "add", "-A", "-f")
        r = run(self.d, "repo-audit.py")
        self.assertEqual(r.returncode, 1)
        for needle in ("secret-pattern[github-token]", "tracked-binary", "forbidden-path"):
            self.assertIn(needle, r.stdout)
        self.assertNotIn(token, r.stdout + r.stderr)


class IgnoreCheck(Base):
    def test_unanchored_pattern_is_caught_and_anchored_passes(self):
        self.write("app/PCManager/Views/Capture/Foo.cs", "class A{}")
        self.write(".gitignore", "capture/\n")
        r = run(self.d, "ignore-check.py")
        self.assertEqual(r.returncode, 1)
        self.assertIn("Capture/Foo.cs", r.stdout)
        self.write(".gitignore", "/capture/\n")
        self.assertEqual(run(self.d, "ignore-check.py").returncode, 0)


class NotARepo(unittest.TestCase):
    def test_outside_git_is_an_error_not_a_pass(self):
        d = tempfile.mkdtemp()
        try:
            for script in ("repo-audit.py", "ignore-check.py"):
                r = run(d, script, "--root", d)
                self.assertEqual(r.returncode, 2, script)
                self.assertIn("not inside a git work tree", r.stdout)
        finally:
            shutil.rmtree(d, ignore_errors=True)


if __name__ == "__main__":
    unittest.main()
