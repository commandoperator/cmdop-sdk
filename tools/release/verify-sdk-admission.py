"""Review an exact protected SDK input; no registry credentials or sends."""
import argparse
import importlib.util
import os
from pathlib import Path
import re
import subprocess
import sys

REPO = "commandoperator/cmdop-sdk"
TRUSTED = (
    ".github/workflows/sdk-publish.yml",
    "tools/release/verify-sdk-admission.py",
    "tools/release/verify-release-input.py",
)


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def git(repo, *args):
    return subprocess.check_output(["git", "-C", str(repo), *args],
                                   stderr=subprocess.DEVNULL).decode().strip()


def check_context(env, version):
    require(re.fullmatch(r"(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})\.(0|[1-9][0-9]{0,8})", version),
            "Invalid version")
    tag = "refs/tags/sdk-input-v" + version
    checks = {
        "GITHUB_REPOSITORY": REPO,
        "GITHUB_EVENT_NAME": "workflow_dispatch",
        "GITHUB_ACTOR": "commandoperator",
        "GITHUB_TRIGGERING_ACTOR": "commandoperator",
        "GITHUB_REF": tag,
        "GITHUB_REF_TYPE": "tag",
        "GITHUB_REF_PROTECTED": "true",
        "GITHUB_RUN_ATTEMPT": "1",
        "GITHUB_WORKFLOW_REF": REPO + "/.github/workflows/sdk-publish.yml@" + tag,
    }
    for name, value in checks.items():
        require(env.get(name) == value, "Unqualified " + name)
    require(re.fullmatch(r"[0-9a-f]{40}", env.get("GITHUB_SHA", "")), "Invalid commit")
    return tag, env["GITHUB_SHA"]


def check_mode(env, version, mode):
    require(mode in ("verify", "qualify", "publish"), "Invalid delivery mode")
    if mode == "qualify":
        require(version == "0.0.1", "Qualification is reserved for synthetic 0.0.1")
    if mode == "publish":
        require(not version.startswith("0."), "Reserved smoke versions cannot publish")
        require(env.get("SDK_RELEASE_ENABLED") == "true",
                "Registry delivery has not been activated")
        require(env.get("SDK_NPM_DIRECT_ELIGIBLE") == "true",
                "npm direct-publish policy eligibility is not established")


def check_tree(repo, version, env):
    tag, sha = check_context(env, version)
    main = "refs/remotes/origin/main"
    require(git(repo, "rev-parse", "HEAD") == sha, "Checkout identity mismatch")
    require(git(repo, "rev-parse", tag) == sha, "Input must be a lightweight tag at exact commit")
    require(git(repo, "cat-file", "-t", sha) == "commit", "Input is not a commit")
    require(not git(repo, "status", "--porcelain", "--untracked-files=all"), "Dirty checkout")
    parents = git(repo, "show", "-s", "--format=%P", sha).split()
    require(len(parents) == 1, "Admission must have exactly one parent")
    parent = parents[0]
    require(subprocess.run(["git", "-C", str(repo), "merge-base", "--is-ancestor", parent, main],
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode == 0,
            "Admission parent not on current main")
    for path in TRUSTED:
        require(git(repo, "rev-parse", main + ":" + path) ==
                git(repo, "rev-parse", sha + ":" + path),
                "Trusted workflow or verifier differs from current main")
    files = {"release-input/manifest.json", f"release-input/cmdop-sdk-{version}.tgz",
             f"release-input/cmdop-{version}-py3-none-any.whl",
             f"release-input/cmdop-{version}.tar.gz"}
    actual = set(git(repo, "diff-tree", "--no-commit-id", "--name-status", "--no-renames",
                     "-r", parent, sha).splitlines())
    require(actual == {"A\t" + path for path in files}, "Admission commit contains unexpected changes")
    for path in files:
        entry = git(repo, "ls-tree", sha, "--", path)
        require(entry.startswith("100644 blob ") and entry.endswith("\t" + path),
                "Invalid input tree entry")


def verify(repo, version, pin, env, mode="verify"):
    repo = Path(repo).resolve()
    check_tree(repo, version, env)
    check_mode(env, version, mode)
    script = Path(__file__).with_name("verify-release-input.py")
    spec = importlib.util.spec_from_file_location("release_input", script)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    module.verify(repo / "release-input", version, pin)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("repo")
    parser.add_argument("version")
    parser.add_argument("manifest_sha256")
    parser.add_argument("--mode", choices=("verify", "qualify", "publish"), default="verify")
    args = parser.parse_args()
    try:
        verify(args.repo, args.version, args.manifest_sha256, os.environ, args.mode)
    except (ValueError, OSError, TypeError, KeyError, subprocess.CalledProcessError) as exc:
        print("SDK admission review refused: " + type(exc).__name__, file=sys.stderr)
        return 1
    print("Protected input review passed; this verifier does not publish.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
