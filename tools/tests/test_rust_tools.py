import json, os, shutil, subprocess, sys, tempfile, unittest
from pathlib import Path

TOOLS = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))


def run(script, *args, stdin=None):
    return subprocess.run([sys.executable, os.path.join(TOOLS, script), *args], input=stdin,
                          capture_output=True, text=True)


def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


class UnsafeCheck(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        c = os.path.join(self.d, "rust", "crates")
        write(os.path.join(c, "fpm-core", "src", "lib.rs"), "#![forbid(unsafe_code)]\npub fn f() {}\n")
        write(os.path.join(c, "fpm-win", "src", "lib.rs"), "#![deny(unsafe_op_in_unsafe_fn)]\npub fn g() { unsafe { } }\n")
        write(os.path.join(c, "engine", "src", "lib.rs"), "pub fn h() { unsafe { } }\n")

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def test_clean_tree_passes_with_vendored_warning(self):
        r = run("unsafe-check.py", "--root", self.d)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertIn("WARN", r.stdout)

    def test_fpm_win_is_matched_by_package_name(self):
        c = os.path.join(self.d, "rust", "crates", "win")
        write(os.path.join(c, "Cargo.toml"), '[package]\nname = "fpm-win"\nversion = "0.1.0"\n')
        write(os.path.join(c, "src", "lib.rs"), "#![deny(unsafe_op_in_unsafe_fn)]\npub fn g() { unsafe { } }\n")
        r = run("unsafe-check.py", "--root", self.d)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertNotIn("unsafe outside fpm-win", r.stdout)

    def test_unsafe_in_normal_crate_fails(self):
        write(os.path.join(self.d, "rust", "crates", "fpm-core", "src", "bad.rs"), "fn x() { unsafe { } }\n")
        r = run("unsafe-check.py", "--root", self.d)
        self.assertEqual(r.returncode, 1)
        self.assertIn("bad.rs:1", r.stdout)

    def test_missing_forbid_fails(self):
        write(os.path.join(self.d, "rust", "crates", "fpm-core", "src", "lib.rs"), "pub fn f() {}\n")
        r = run("unsafe-check.py", "--root", self.d)
        self.assertEqual(r.returncode, 1)
        self.assertIn("does not forbid unsafe", r.stdout)

    def test_workspace_lint_inheritance_counts_as_forbid(self):
        write(os.path.join(self.d, "rust", "Cargo.toml"), '[workspace.lints.rust]\nunsafe_code = "forbid"\n')
        c = os.path.join(self.d, "rust", "crates", "fpm-core")
        write(os.path.join(c, "src", "lib.rs"), "pub fn f() {}\n")
        write(os.path.join(c, "Cargo.toml"), '[package]\nname = "fpm-core"\n[lints]\nworkspace = true\n')
        self.assertEqual(run("unsafe-check.py", "--root", self.d).returncode, 0)
        write(os.path.join(c, "Cargo.toml"), '[package]\nname = "fpm-core"\n')
        self.assertEqual(run("unsafe-check.py", "--root", self.d).returncode, 1)

    def test_word_in_comment_or_string_is_ignored(self):
        write(os.path.join(self.d, "rust", "crates", "fpm-core", "src", "lib.rs"),
              '#![forbid(unsafe_code)]\n// unsafe is banned\nconst S: &str = "unsafe";\n')
        self.assertEqual(run("unsafe-check.py", "--root", self.d).returncode, 0)

    def test_missing_layout_is_error_not_pass(self):
        e = tempfile.mkdtemp()
        try:
            self.assertEqual(run("unsafe-check.py", "--root", e).returncode, 2)
        finally:
            shutil.rmtree(e, ignore_errors=True)


def meta(deps):
    """deps: {pkg: [deps]} -> minimal cargo metadata"""
    names = set(deps) | {d for v in deps.values() for d in v}
    pk = [{"id": n, "name": n} for n in sorted(names)]
    nodes = [{"id": n, "deps": [{"pkg": d} for d in deps.get(n, [])]} for n in sorted(names)]
    return json.dumps({"packages": pk, "resolve": {"nodes": nodes}, "workspace_members": sorted(deps)})


class NoNetwork(unittest.TestCase):
    def test_clean(self):
        r = run("rust-nonetwork-check.py", "-", stdin=meta({"fpm-core": ["serde"], "fpm-dl": ["reqwest"]}))
        self.assertEqual(r.returncode, 0, r.stdout)

    def test_transitive_network_dep_in_wrong_crate_fails(self):
        r = run("rust-nonetwork-check.py", "-", stdin=meta({"fpm-cleanup": ["helper"], "helper": ["hyper"]}))
        self.assertEqual(r.returncode, 1)
        self.assertIn("fpm-cleanup", r.stdout)

    def test_bad_input_is_error(self):
        self.assertEqual(run("rust-nonetwork-check.py", "-", stdin="not json").returncode, 2)


class Golden(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def vec(self, **kw):
        v = {"name": "a", "source": "SafetyGuardTests.Denies_system32", "input": {"p": "C:\\Windows"}, "expected": {"allow": False}}
        v.update(kw); return v

    def put(self, comp, vectors, schema=1, component=None):
        write(os.path.join(self.d, "contracts", "golden", comp, "x.json"),
              json.dumps({"schema": schema, "component": component or comp, "vectors": vectors}))

    def test_good(self):
        self.put("safety", [self.vec()])
        self.assertEqual(run("golden-check.py", "--root", self.d).returncode, 0)

    def test_missing_source_and_duplicate_fail(self):
        self.put("safety", [self.vec(source=""), self.vec()])
        r = run("golden-check.py", "--root", self.d)
        self.assertEqual(r.returncode, 1)
        self.assertIn("source", r.stdout)
        self.put("safety", [self.vec(), self.vec()])
        self.assertIn("duplicate", run("golden-check.py", "--root", self.d).stdout)

    def test_wrong_component_or_schema_fails(self):
        self.put("safety", [self.vec()], schema=2, component="other")
        r = run("golden-check.py", "--root", self.d)
        self.assertEqual(r.returncode, 1)
        self.assertIn("schema", r.stdout); self.assertIn("component", r.stdout)

    def test_missing_dir_is_error(self):
        self.assertEqual(run("golden-check.py", "--root", self.d).returncode, 2)




class SizeAudit(unittest.TestCase):
    def setUp(self):
        self.d = tempfile.mkdtemp()
        r = self.d
        write(os.path.join(r, ".git", "HEAD"), "x")
        write(os.path.join(r, "rust", "Cargo.toml"), "x")
        write(os.path.join(r, "rust", "target", "debug", "a.bin"), "a" * 5000)
        write(os.path.join(r, "app", "App.csproj"), "x")
        write(os.path.join(r, "app", "bin", "Debug", "a.dll"), "b" * 3000)
        write(os.path.join(r, "app", "obj", "x.json"), "c")
        write(os.path.join(r, "artifacts", "cap.png"), "d" * 2000)
        write(os.path.join(r, "src", "target", "Source.cs"), "real source named target")  # no Cargo.toml sibling
        write(os.path.join(r, "reference", "mdm", "Cargo.toml"), "x")
        write(os.path.join(r, "reference", "mdm", "target", "big.bin"), "e" * 4000)
        write(os.path.join(r, "reference", "mdm", "src", "main.rs"), "fn main(){}")
        write(os.path.join(r, ".git", "objects", "pack", "p"), "f" * 100)

    def tearDown(self):
        shutil.rmtree(self.d, ignore_errors=True)

    def exists(self, *p):
        return os.path.exists(os.path.join(self.d, *p))

    def test_report_only_deletes_nothing(self):
        r = run("size-audit.py", "--root", self.d)
        self.assertEqual(r.returncode, 0, r.stdout)
        self.assertIn("Report only", r.stdout)
        self.assertTrue(self.exists("rust", "target"))

    def test_dry_run_deletes_nothing_but_lists(self):
        r = run("size-audit.py", "--root", self.d, "--clean")
        self.assertIn("DRY RUN", r.stdout); self.assertIn("rust" + os.sep + "target", r.stdout)
        self.assertTrue(self.exists("rust", "target"))

    def test_yes_deletes_only_regenerable(self):
        r = run("size-audit.py", "--root", self.d, "--clean", "--yes")
        self.assertEqual(r.returncode, 0, r.stdout)
        for gone in (("rust", "target"), ("app", "bin"), ("app", "obj"), ("artifacts",), ("reference", "mdm", "target")):
            self.assertFalse(self.exists(*gone), gone)
        for kept in (("src", "target", "Source.cs"), ("reference", "mdm", "src", "main.rs"), (".git", "HEAD"),
                     (".git", "objects", "pack", "p"), ("app", "App.csproj"), ("rust", "Cargo.toml")):
            self.assertTrue(self.exists(*kept), kept)

    def test_bad_root_refused(self):
        e = tempfile.mkdtemp()
        try:
            self.assertEqual(run("size-audit.py", "--root", e, "--clean", "--yes").returncode, 2)
        finally:
            shutil.rmtree(e, ignore_errors=True)



class RegistryCheck(unittest.TestCase):
    def run_tool(self, mutate=None):
        import json, shutil
        d = Path(tempfile.mkdtemp())
        self.addCleanup(shutil.rmtree, d, True)
        src = Path(__file__).resolve().parents[2]
        (d / "data/features").mkdir(parents=True)
        for n in ("registry.json", "registry.schema.json"):
            shutil.copy(src / "data/features" / n, d / "data/features" / n)
        if mutate:
            p = d / "data/features/registry.json"
            reg = json.loads(p.read_text(encoding="utf-8"))
            mutate(reg)
            p.write_text(json.dumps(reg), encoding="utf-8")
        return subprocess.run([sys.executable, str(src / "tools/registry-check.py"), "--root", str(d)],
                              capture_output=True, text=True)

    def test_real_registry_ok(self):
        r = self.run_tool()
        self.assertEqual(r.returncode, 0, r.stdout)

    def test_unknown_requirement_fails(self):
        r = self.run_tool(lambda g: g["features"][5]["requires"].append("nope.x"))
        self.assertEqual(r.returncode, 1)
        self.assertIn("unknown", r.stdout)

    def test_debloat_default_on_fails(self):
        def m(g):
            for f in g["features"]:
                if f["id"] == "advanced.debloat-windows": f["default_on"] = True
        r = self.run_tool(m)
        self.assertEqual(r.returncode, 1)
        self.assertIn("debloat must be off", r.stdout)

    def test_cycle_fails(self):
        def m(g):
            d = {f["id"]: f for f in g["features"]}
            d["clean.quick"]["requires"].append("clean.deep")
            d["clean.deep"]["requires"].append("clean.quick")
        r = self.run_tool(m)
        self.assertEqual(r.returncode, 1)

    def test_missing_layout_exit2(self):
        src = Path(__file__).resolve().parents[2]
        r = subprocess.run([sys.executable, str(src / "tools/registry-check.py"), "--root", tempfile.mkdtemp()],
                           capture_output=True, text=True)
        self.assertEqual(r.returncode, 2)


if __name__ == "__main__":
    unittest.main()
