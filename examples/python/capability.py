"""Run only what the owner approved: a function of a computer, without access to its commands or files.

    python capability.py                              lists the approved functions
    python capability.py <function> [JSON arguments]  runs one
"""

import json
import sys

import cmdop

with cmdop.connect() as client:
    if len(sys.argv) < 2:
        for row in client.capabilities_list():
            print(f"{row.name} on {row.machine}: {row.description} ({row.state})")
        raise SystemExit(0)

    name, args = sys.argv[1], json.loads(sys.argv[2] if len(sys.argv) > 2 else "{}")
    try:
        # It waits up to ten minutes, also when the function takes its time.
        print(json.dumps(client.capability(name, args), ensure_ascii=False, separators=(",", ":")))
    except cmdop.CmdopError as error:
        if error.code != "capability_changed":
            raise
        # The program behind the function is not the one the owner approved. Trying again does not help.
        print(f"{name} has changed; its owner has to approve it again")
        raise SystemExit(1) from None
