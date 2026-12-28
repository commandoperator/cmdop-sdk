"""The stable CMDOP release, after its signature was verified: release.py version | release.py sha256 <amd64|arm64>

The list of a release is signed with Ed25519, and every CMDOP client accepts it only with one of these keys. The same is
asked here, before a client goes into the image. Needs OpenSSL 3.
"""
import json
import os
import subprocess
import sys
import tempfile
import urllib.request

URL = "https://install.cmdop.ai/releases/stable.json"
KEYS = {"cmdop-release-2026-11": "aa873cc18eaf6a2810ff8d66d07b2a42bb7e06ef0cb2b2a8c0d0ce691cfba738"}
ARTIFACTS = {"amd64": "machine-linux-x86_64", "arm64": "machine-linux-aarch64"}


def verified(text: str) -> dict:
    """The signed part, once a known key has signed exactly its bytes."""
    start = text.index('"signed":') + len('"signed":')
    while text[start].isspace():
        start += 1
    signed, end = json.JSONDecoder().raw_decode(text, start)
    document = json.loads(text)
    if document["signed"] != signed:
        raise SystemExit("release list: unexpected shape")
    for signature in document["signatures"]:
        key = KEYS.get(signature["key_id"])
        if key is None or signature["algorithm"] != "ed25519":
            continue
        with tempfile.TemporaryDirectory() as folder:
            def put(name: str, data: bytes) -> str:
                path = os.path.join(folder, name)
                with open(path, "wb") as file:
                    file.write(data)
                return path

            # A raw Ed25519 key in the wrapping that OpenSSL reads.
            public = put("key", bytes.fromhex("302a300506032b6570032100" + key))
            body = put("body", text[start:end].encode())
            value = put("signature", bytes.fromhex(signature["value"]))
            done = subprocess.run(["openssl", "pkeyutl", "-verify", "-pubin", "-keyform", "DER", "-inkey", public,
                                   "-rawin", "-in", body, "-sigfile", value], capture_output=True, text=True)
        if done.returncode == 0:
            return signed
        raise SystemExit("release list: the signature is wrong")
    raise SystemExit("release list: not signed with a known key")


def main() -> None:
    if len(sys.argv) > 1 and sys.argv[1] == "selftest":
        text = fetch()
        verified(text)
        try:
            verified(text.replace('"channel":', '"channel" :', 1))
        except SystemExit:
            print("a changed list is refused")
            return
        raise SystemExit("a changed list was accepted")
    release = verified(fetch())
    if release["product"] != "ai.cmdop" or release["channel"] != "stable":
        raise SystemExit("release list: another product or channel")
    if sys.argv[1] == "version":
        print(release["version"])
    else:
        print(next(a["sha256"] for a in release["artifacts"] if a["id"] == ARTIFACTS[sys.argv[2]]))


def fetch() -> str:
    # The service in front of the address refuses Python's own name.
    request = urllib.request.Request(URL, headers={"User-Agent": "curl/8"})
    with urllib.request.urlopen(request, timeout=30) as answer:
        return answer.read().decode()


if __name__ == "__main__":
    main()
