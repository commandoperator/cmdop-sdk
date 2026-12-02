"""A command that outlives the wait: exec_run answers after wait_secs with a task, task_output reads the end.
Requires EXAMPLES_EXEC=1 and CMDOP_MACHINE (a macOS or Linux machine on cmdop 0.1.31 or later)."""

import os
import time

import cmdop

MARKER = "long command finished"


def main():
    if os.environ.get("EXAMPLES_EXEC") != "1":
        raise SystemExit("opt_in_required: EXAMPLES_EXEC=1")
    target = os.environ.get("CMDOP_MACHINE", "").strip()
    if not target:
        raise SystemExit("explicit_machine_id_required")
    with cmdop.connect() as client:
        rows = [row for row in client.machines_list() if row.id == target and row.state == "online"]
        if len(rows) != 1 or "exec_run" not in rows[0].tools or rows[0].os not in ("macos", "linux"):
            raise RuntimeError("target_unavailable_or_unsupported")
        box = client.machine(target)
        # Answer after 2 seconds; the command needs 6, so it goes on as a task (timeout_secs still bounds it).
        first = box.exec_run(command=f"sleep 6; echo '{MARKER}'", wait_secs=2, timeout_secs=30, deadline=20)
        if not first.running or first.task is None:
            raise RuntimeError("expected_running_task: the machine's cmdop may be older than 0.1.31")
        print(f"still running after 2 s; task {first.task}")
        for _ in range(30):
            time.sleep(1)
            out = box.task_output(task=first.task, deadline=15)
            if not out.running:
                break
        else:
            raise RuntimeError("task_did_not_end")
        if out.exit_code != 0 or out.signal is not None or MARKER not in out.text:
            raise RuntimeError("task_not_successful")
        print(f"task {first.task} ended with exit code 0: {MARKER}")


if __name__ == "__main__":
    main()
