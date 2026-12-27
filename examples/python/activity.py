"""What did my agents and programs do today? One timeline over all your computers.

    python activity.py [hours]
"""

import sys
import time

import cmdop

hours = int(sys.argv[1]) if len(sys.argv) > 1 else 24
since = int(time.time()) - hours * 3600


def clock(seconds):
    return time.strftime("%H:%M", time.gmtime(seconds))


with cmdop.connect() as client:
    history = client.history_search(since=since, kind=["tasks", "calls"], limit=100)
    running = client.tasks_list().tasks

lines = []
for call in history.calls or []:
    result = "refused" if call.refused else call.outcome or "running"
    lines.append((call.started, f"{call.machine_name}  {call.author}  {call.tool}  {result}"))
for task in history.tasks or []:
    command = " ".join(task.argv or []) or "(hidden)"
    result = task.state if task.code is None else f"exit {task.code}"
    lines.append((task.created, f"{task.machine_name}  {task.author}  $ {command}  {result}"))

for at, line in sorted(lines):
    print(f"{clock(at)}  {line}")
print(f"{len(lines)} entries in {hours} hours (UTC), {len(running)} still running")
