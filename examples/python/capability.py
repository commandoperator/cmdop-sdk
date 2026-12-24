"""Run one function the owner of a machine approved and granted to this token, such as a tool of a local MCP server.
Requires EXAMPLES_EXEC=1 (the function is the owner's program), CMDOP_MACHINE and CMDOP_CAPABILITY, its name;
CMDOP_CAPABILITY_ARGS holds its arguments as a JSON object. The token needs no exec, only the grant of this function."""

import json
import os

import cmdop


def main():
    if os.environ.get("EXAMPLES_EXEC") != "1":
        raise SystemExit("opt_in_required: EXAMPLES_EXEC=1")
    target = os.environ.get("CMDOP_MACHINE", "").strip()
    name = os.environ.get("CMDOP_CAPABILITY", "").strip()
    if not target or not name:
        raise SystemExit("explicit_machine_id_and_capability_required")
    args = json.loads(os.environ.get("CMDOP_CAPABILITY_ARGS") or "{}")
    with cmdop.connect() as client:
        if name not in [row.name for row in client.capabilities_list(machine=target)]:
            raise RuntimeError("not_granted_or_machine_offline")
        try:
            print(json.dumps(client.capability(name, args, machine=target)))
        except cmdop.CmdopError as error:
            if error.code == "capability_changed":
                raise SystemExit(error.message) from None  # The owner approves it again; a retry does not help.
            raise


if __name__ == "__main__":
    main()
