"""Free disk space: look first, ask the person at that computer, then clean.

    python cleanup.py <computer>              only looks
    python cleanup.py <computer> --apply      asks on that computer's screen, then removes old caches
"""

import sys

import cmdop

args = [arg for arg in sys.argv[1:] if arg != "--apply"]
if len(args) != 1:
    sys.exit(__doc__)

# Caches that npm, pnpm and Cargo download again when they need them. Nothing else is ever touched.
OLD_CACHES = {"targets": ["cache:npm", "cache:pnpm", "cache:cargo"], "older_than_days": 30}


def mb(count):
    return f"{count // 1_000_000} MB"


with cmdop.connect() as client:
    box = client.machine(args[0])
    usage = box.disk.usage(**OLD_CACHES)
    for target in usage.targets:
        print(f"{target.label}: {mb(target.cleanable_bytes)} of {mb(target.bytes)} not used for 30 days")

    if "--apply" not in sys.argv:
        print("nothing removed; add --apply to ask and clean")
        raise SystemExit(0)

    # You gave the permission with --apply and the token's access. The person can only stop it.
    reply = box.person.ask(
        question=f"Remove {mb(usage.cleanable_bytes)} of old caches?",
        options=[{"id": "clean", "label": "Remove them"}, {"id": "keep", "label": "Keep them"}],
    )
    if reply.outcome != "answered" or reply.answer != "clean":
        print("nothing removed; nobody agreed on that computer")
        raise SystemExit(0)

    done = box.disk.clean(**OLD_CACHES, dry_run=False)
    for target in done.targets:
        if target.left:
            print(f"{target.target}: left, {target.left}")
    print(f"removed: {mb(done.freed_bytes)}")
