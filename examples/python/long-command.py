"""Start a long command, close the laptop, come back for the result.

    python long-command.py start <computer> <command>
    python long-command.py follow <computer> <task>
"""

import sys
import time

import cmdop

if len(sys.argv) < 4 or sys.argv[1] not in ("start", "follow"):
    sys.exit(__doc__)
action, computer, rest = sys.argv[1], sys.argv[2], sys.argv[3:]

with cmdop.connect() as client:
    box = client.machine(computer)
    if action == "start":
        # The task belongs to that computer now. This program may end, and so may its network.
        task = box.task.start(command=" ".join(rest), cwd=box.sys.info().home)
        print(f"started: task {task.task} on {computer}")
        print(f"come back with: follow {computer} {task.task}")
        raise SystemExit(0)

    shown = ""
    while True:
        now = box.task.output(task=int(rest[0]), lines=20)
        lines = now.text.split("\n")
        last = next((line for line in reversed(lines) if line.strip()), "")
        if last != shown:
            print(last, flush=True)
            shown = last
        if not now.running:
            break
        time.sleep(2)

if now.exit_code is None:
    print("--- ended by a signal")
    raise SystemExit(1)
print(f"--- exit {now.exit_code}")
raise SystemExit(0 if now.exit_code == 0 else 1)
