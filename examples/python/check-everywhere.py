"""Run one command on every computer that is online: a small test matrix on your own hardware.

    python check-everywhere.py <program> [arguments]      for example: python check-everywhere.py git --version
"""

import sys
from concurrent.futures import ThreadPoolExecutor

import cmdop

argv = sys.argv[1:]
if not argv:
    sys.exit(__doc__)

with cmdop.connect() as client:

    def check(machine):
        if machine.state != "online":
            return None, machine.state
        try:
            # `argv` runs the program itself: no shell, so nothing in the arguments is interpreted.
            result = client.machine(machine.id).exec_run(argv=argv, timeout_secs=60)
        except cmdop.CmdopError as error:
            return None, error.code
        passed = result.exit_code == 0
        said = (result.stdout if passed else result.stderr).strip().split("\n")
        return passed, said[0] if passed else said[-1]

    machines = client.machines_list()
    with ThreadPoolExecutor() as pool:
        answers = list(pool.map(check, machines))

for machine, (passed, said) in zip(machines, answers):
    word = {True: "ok", False: "FAILED", None: "not run"}[passed]
    print(f"{word}  {machine.name} ({machine.os} {machine.arch}): {said}")

passed = sum(answer[0] is True for answer in answers)
failed = sum(answer[0] is False for answer in answers)
print(f"{passed} passed, {failed} failed, {len(answers) - passed - failed} not run")
raise SystemExit(0 if passed and not failed else 1)
