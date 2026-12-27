"""Run a command on one of your computers and watch it live.

    python command.py <computer> [command]
"""

import sys

import cmdop

if len(sys.argv) < 2:
    sys.exit(__doc__)
computer, command = sys.argv[1], " ".join(sys.argv[2:]) or "uname -a"

with cmdop.connect() as client:
    # Leaving the loop early, or Ctrl+C, stops the command on that computer too.
    run = client.machine(computer).stream(command)
    for piece in run:
        out = sys.stderr if piece.stream == "stderr" else sys.stdout
        print(piece.data, end="", file=out, flush=True)
    result = run.result

if result.timed_out:
    raise SystemExit("--- stopped: it ran too long")
ended = "ended by a signal" if result.exit_code is None else f"exit {result.exit_code}"
print(f"--- {ended}, {result.duration_ms} ms")
raise SystemExit(0 if result.exit_code == 0 else 1)
