import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
VERIFY = ROOT / "tools/release/verify-release-input.py"
VERSION = "0.0.0"


class ReleaseInputTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.bundle = Path(self.tmp.name) / "bundle"
        self.bundle.mkdir()
        artifacts = []
        for role, name in (("npm", "cmdop-sdk-0.0.0.tgz"),
                           ("wheel", "cmdop-0.0.0-py3-none-any.whl"),
                           ("sdist", "cmdop-0.0.0.tar.gz")):
            data = ("Synthetic invalid package: " + role).encode()
            (self.bundle / name).write_bytes(data)
            artifacts.append(dict(role=role, name=name, size=len(data),
                                  sha256=hashlib.sha256(data).hexdigest()))
        (self.bundle / "manifest.json").write_text(json.dumps(
            dict(schema=1, version=VERSION, artifacts=artifacts)))
        self.pin = self.digest()

    def tearDown(self):
        self.tmp.cleanup()

    def digest(self):
        return hashlib.sha256((self.bundle / "manifest.json").read_bytes()).hexdigest()

    def run_verify(self, expect, version=VERSION, pin=None):
        result = subprocess.run([sys.executable, str(VERIFY), str(self.bundle), version,
                                 self.pin if pin is None else pin], capture_output=True)
        self.assertEqual(result.returncode, expect, result.stdout + result.stderr)

    def edit_manifest(self, fn):
        p = self.bundle / "manifest.json"
        manifest = json.loads(p.read_text())
        fn(manifest)
        p.write_text(json.dumps(manifest))
        return self.digest()

    def test_exact_bytes(self):
        self.run_verify(0)

    def test_wrong_pin(self):
        self.run_verify(1, pin="0" * 64)

    def test_wrong_version(self):
        self.run_verify(1, version="0.0.1")

    def test_corrupt_same_size(self):
        p = self.bundle / "cmdop-sdk-0.0.0.tgz"
        original = p.read_bytes()
        p.write_bytes(bytes([original[0] ^ 1]) + original[1:])
        self.run_verify(1)

    def test_extra_file(self):
        (self.bundle / "extra").write_bytes(b"extra")
        self.run_verify(1)

    def test_missing_file(self):
        (self.bundle / "cmdop-0.0.0.tar.gz").unlink()
        self.run_verify(1)

    def test_symlink(self):
        p = self.bundle / "cmdop-sdk-0.0.0.tgz"
        dst = Path(self.tmp.name) / "target"
        p.rename(dst)
        p.symlink_to(dst)
        self.run_verify(1)

    def test_duplicate_role_with_new_pin(self):
        pin = self.edit_manifest(lambda m: m["artifacts"].__setitem__(1, m["artifacts"][0]))
        self.run_verify(1, pin=pin)

    def test_private_extra_field_with_new_pin(self):
        pin = self.edit_manifest(lambda m: m.update({"internal": "synthetic"}))
        self.run_verify(1, pin=pin)

    def test_path_traversal_with_new_pin(self):
        pin = self.edit_manifest(lambda m: m["artifacts"][0].update({"name": "../archive"}))
        self.run_verify(1, pin=pin)

    def test_duplicate_json_key_with_new_pin(self):
        p = self.bundle / "manifest.json"
        p.write_text(p.read_text().replace('"schema": 1', '"schema": 1, "schema": 1'))
        self.run_verify(1, pin=self.digest())

    def test_empty_archive(self):
        (self.bundle / "cmdop-sdk-0.0.0.tgz").write_bytes(b"")
        self.run_verify(1)


if __name__ == "__main__":
    unittest.main()
