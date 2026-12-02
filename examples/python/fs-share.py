"""One file of a computer as a link the user opens on their CMDOP page (audio and video play there).
Requires EXAMPLES_WRITE=1 (the server keeps the link) and CMDOP_MACHINE (a macOS or Linux machine);
the token needs read on that machine. The link asks the owner to sign in; it is not a secret."""

import os
import time

import cmdop

HOSTS = {"macos": "/private/etc/hosts", "linux": "/etc/hosts"}


def main():
    if os.environ.get("EXAMPLES_WRITE") != "1":
        raise SystemExit("opt_in_required: EXAMPLES_WRITE=1")
    target = os.environ.get("CMDOP_MACHINE", "").strip()
    if not target:
        raise SystemExit("explicit_machine_id_required")
    with cmdop.connect() as client:
        rows = [row for row in client.machines_list() if row.id == target and row.state == "online"]
        if len(rows) != 1 or rows[0].os not in HOSTS:
            raise RuntimeError("target_unavailable_or_unsupported")
        shared = client.fs_share(machine=target, path=HOSTS[rows[0].os], expires="1h", deadline=20)
        left = shared.expires_at - time.time()
        if not shared.url.startswith("https://") or shared.name != "hosts" or shared.size <= 0 or not 0 < left <= 3700:
            raise RuntimeError("unexpected_share")
        print(f"{shared.name} ({shared.size} bytes, {shared.type}) for about {round(left / 60)} min: {shared.url}")


if __name__ == "__main__":
    main()
