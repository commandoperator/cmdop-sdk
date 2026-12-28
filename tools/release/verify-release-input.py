"""Verify exact release-input bytes; never unpack, execute, install or publish.

The expected version and manifest digest must come from independently
reviewed release admission. Matching bytes alone do not authorize delivery.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import stat
import sys

MAX_MANIFEST = 16384
MAX_ARCHIVE = 10 * 1024 * 1024


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def read_regular(path, limit):
    with os.fdopen(os.open(path, os.O_RDONLY | os.O_NOFOLLOW | os.O_NONBLOCK), "rb") as stream:
        info = os.fstat(stream.fileno())
        require(stat.S_ISREG(info.st_mode) and 0 < info.st_size <= limit, "Invalid file type or size")
        data = stream.read(limit + 1)
        require(len(data) == info.st_size, "File length changed or exceeds limit")
        return data


def unique_pairs(pairs):
    result = {}
    for key, value in pairs:
        require(key not in result, "Duplicate manifest key")
        result[key] = value
    return result


def verify(directory, version, pin):
    require(re.fullmatch(r"(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)", version)
            and len(version) <= 32, "Invalid expected version")
    require(re.fullmatch(r"[0-9a-f]{64}", pin), "Invalid expected manifest digest")
    directory = Path(directory)
    require(not directory.is_symlink() and directory.is_dir(), "Invalid input directory")
    names = {
        "npm": f"cmdop-sdk-{version}.tgz",
        "wheel": f"cmdop-{version}-py3-none-any.whl",
        "sdist": f"cmdop-{version}.tar.gz",
    }
    require({p.name for p in directory.iterdir()} == set(names.values()) | {"manifest.json"},
            "Unexpected input inventory")
    raw = read_regular(directory / "manifest.json", MAX_MANIFEST)
    require(hashlib.sha256(raw).hexdigest() == pin, "Manifest digest mismatch")
    manifest = json.loads(raw, object_pairs_hook=unique_pairs)
    require(isinstance(manifest, dict) and set(manifest) == {"schema", "version", "artifacts"}
            and type(manifest["schema"]) is int and manifest["schema"] == 1
            and manifest["version"] == version, "Manifest identity mismatch")
    require(isinstance(manifest["artifacts"], list) and len(manifest["artifacts"]) == 3,
            "Manifest artifact count mismatch")
    seen = set()
    for row in manifest["artifacts"]:
        require(isinstance(row, dict) and set(row) == {"role", "name", "size", "sha256"},
                "Unexpected artifact fields")
        role = row["role"]
        require(isinstance(role, str) and role in names and role not in seen
                and row["name"] == names[role], "Artifact identity mismatch")
        seen.add(role)
        require(type(row["size"]) is int and 0 < row["size"] <= MAX_ARCHIVE
                and isinstance(row["sha256"], str)
                and re.fullmatch(r"[0-9a-f]{64}", row["sha256"]), "Invalid artifact metadata")
        data = read_regular(directory / names[role], MAX_ARCHIVE)
        require(len(data) == row["size"] and hashlib.sha256(data).hexdigest() == row["sha256"],
                "Artifact size or digest mismatch")
    require(seen == set(names), "Incomplete artifact roles")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory")
    parser.add_argument("version")
    parser.add_argument("manifest_sha256")
    args = parser.parse_args()
    try:
        verify(args.directory, args.version, args.manifest_sha256)
    except (OSError, ValueError, TypeError, KeyError) as exc:
        # Never echo untrusted data, archive contents or paths.
        print("Release input refused: " + type(exc).__name__, file=sys.stderr)
        return 1
    print("Exact three-artifact input verified; no publication authorization implied.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
