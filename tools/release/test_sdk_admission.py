import hashlib
import importlib.util
import json
from pathlib import Path
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
SPEC = importlib.util.spec_from_file_location("sdk_admission", ROOT / "tools/release/verify-sdk-admission.py")
ADMISSION = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(ADMISSION)

VERSION = "0.0.0"
TAG = "refs/tags/sdk-input-v" + VERSION


class AdmissionTest(unittest.TestCase):
    def git(self, *args):
        return subprocess.check_output(["git", "-C", str(self.repo), *args],
                                       stderr=subprocess.DEVNULL).decode().strip()

    def commit(self, message):
        self.git("add", "-A")
        self.git("commit", "-qm", message)
        return self.git("rev-parse", "HEAD")

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.repo = Path(self.tmp.name) / "repo"
        self.repo.mkdir()
        self.git("init", "-q", "-b", "main")
        self.git("config", "user.name", "SDK test")
        self.git("config", "user.email", "sdk-test@example.invalid")
        for name in ADMISSION.TRUSTED:
            path = self.repo / name
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes((ROOT / name).read_bytes())
        self.parent = self.commit("reviewed main")
        self.git("update-ref", "refs/remotes/origin/main", self.parent)
        self.git("switch", "-q", "--detach", self.parent)
        bundle = self.repo / "release-input"
        bundle.mkdir()
        artifacts = []
        for role, name in (("npm", "cmdop-sdk-0.0.0.tgz"),
                           ("wheel", "cmdop-0.0.0-py3-none-any.whl"),
                           ("sdist", "cmdop-0.0.0.tar.gz")):
            data = ("Invalid synthetic archive: " + role).encode()
            (bundle / name).write_bytes(data)
            artifacts.append(dict(role=role, name=name, size=len(data),
                                  sha256=hashlib.sha256(data).hexdigest()))
        manifest = json.dumps(dict(schema=1, version=VERSION, artifacts=artifacts)).encode()
        (bundle / "manifest.json").write_bytes(manifest)
        self.pin = hashlib.sha256(manifest).hexdigest()
        self.sha = self.commit("synthetic admission")
        self.git("tag", "sdk-input-v" + VERSION, self.sha)
        self.env = {
            "GITHUB_REPOSITORY": ADMISSION.REPO,
            "GITHUB_EVENT_NAME": "workflow_dispatch",
            "GITHUB_ACTOR": "commandoperator",
            "GITHUB_TRIGGERING_ACTOR": "commandoperator",
            "GITHUB_REF": TAG,
            "GITHUB_REF_TYPE": "tag",
            "GITHUB_REF_PROTECTED": "true",
            "GITHUB_RUN_ATTEMPT": "1",
            "GITHUB_WORKFLOW_REF": ADMISSION.REPO + "/.github/workflows/sdk-publish.yml@" + TAG,
            "GITHUB_SHA": self.sha,
        }

    def verify(self):
        ADMISSION.verify(self.repo, VERSION, self.pin, self.env)

    def retag(self):
        self.sha = self.git("rev-parse", "HEAD")
        self.git("tag", "-f", "sdk-input-v" + VERSION, self.sha)
        self.env["GITHUB_SHA"] = self.sha

    def replace_admission(self):
        self.git("commit", "--amend", "-qm", "changed admission")
        self.retag()

    def test_reviewed_tag(self):
        self.verify()

    def test_context_mismatch(self):
        bad = {"GITHUB_REPOSITORY": "other/repo", "GITHUB_EVENT_NAME": "push",
               "GITHUB_ACTOR": "other", "GITHUB_TRIGGERING_ACTOR": "other",
               "GITHUB_REF": "refs/heads/main", "GITHUB_REF_TYPE": "branch",
               "GITHUB_REF_PROTECTED": "false", "GITHUB_RUN_ATTEMPT": "2",
               "GITHUB_WORKFLOW_REF": "other/workflow", "GITHUB_SHA": "invalid"}
        for key, value in bad.items():
            with self.subTest(key=key):
                old = self.env[key]
                try:
                    self.env[key] = value
                    with self.assertRaises(ValueError):
                        self.verify()
                finally:
                    self.env[key] = old

    def test_publish_is_disabled_by_default(self):
        with self.assertRaises(ValueError):
            ADMISSION.check_mode({}, "3.7.0", "publish")

    def test_publish_requires_both_eligibility_flags(self):
        for env in ({}, {"SDK_RELEASE_ENABLED": "true"}, {"SDK_NPM_DIRECT_ELIGIBLE": "true"}):
            with self.subTest(env=env), self.assertRaises(ValueError):
                ADMISSION.check_mode(env, "3.7.0", "publish")
        ADMISSION.check_mode({"SDK_RELEASE_ENABLED": "true", "SDK_NPM_DIRECT_ELIGIBLE": "true"},
                             "3.7.0", "publish")

    def test_synthetic_versions_never_publish(self):
        env = {"SDK_RELEASE_ENABLED": "true", "SDK_NPM_DIRECT_ELIGIBLE": "true"}
        for version in ("0.0.0", "0.0.1", "0.9.9"):
            with self.subTest(version=version), self.assertRaises(ValueError):
                ADMISSION.check_mode(env, version, "publish")

    def test_qualification_reserved_version(self):
        ADMISSION.check_mode({}, "0.0.1", "qualify")
        for version in ("0.0.0", "3.7.0"):
            with self.assertRaises(ValueError):
                ADMISSION.check_mode({}, version, "qualify")

    def test_unknown_delivery_mode(self):
        with self.assertRaises(ValueError):
            ADMISSION.check_mode({}, "3.7.0", "stage")

    def test_changed_input_pin(self):
        self.pin = "0" * 64
        with self.assertRaises(ValueError):
            self.verify()

    def test_dirty_checkout(self):
        (self.repo / "extra").write_text("untracked")
        with self.assertRaises(ValueError):
            self.verify()

    def test_admission_changes_workflow(self):
        path = self.repo / ADMISSION.TRUSTED[0]
        path.write_text(path.read_text() + "\n# changed\n")
        self.git("add", "-A")
        self.replace_admission()
        with self.assertRaises(ValueError):
            self.verify()

    def test_admission_extra_path(self):
        (self.repo / "extra").write_text("not an input archive")
        self.git("add", "-A")
        self.replace_admission()
        with self.assertRaises(ValueError):
            self.verify()

    def test_annotated_tag(self):
        self.git("tag", "-f", "-a", "sdk-input-v" + VERSION, "-m", "annotated", self.sha)
        with self.assertRaises(ValueError):
            self.verify()

    def test_unrelated_parent(self):
        self.git("switch", "-q", "--orphan", "unrelated")
        (self.repo / "unrelated").write_text("other")
        other = self.commit("unrelated")
        self.git("update-ref", "refs/remotes/origin/main", other)
        self.git("switch", "-q", "--detach", self.sha)
        with self.assertRaises(ValueError):
            self.verify()

    def test_new_main_editorial_change(self):
        self.git("switch", "-q", "main")
        (self.repo / "README.md").write_text("editorial update")
        self.git("update-ref", "refs/remotes/origin/main", self.commit("editorial"))
        self.git("switch", "-q", "--detach", self.sha)
        self.verify()

    def test_new_main_verifier_change(self):
        self.git("switch", "-q", "main")
        path = self.repo / ADMISSION.TRUSTED[1]
        path.write_text(path.read_text() + "\n# new policy\n")
        self.git("update-ref", "refs/remotes/origin/main", self.commit("new policy"))
        self.git("switch", "-q", "--detach", self.sha)
        with self.assertRaises(ValueError):
            self.verify()


if __name__ == "__main__":
    unittest.main()
