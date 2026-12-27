"""Send a source file to the strong computer, build it there, get a link to the result.

    python build-elsewhere.py <computer> <file> <build command> <result file>
    for example: python build-elsewhere.py studio main.c "cc -O2 -o hello main.c" hello
"""

import sys
import time
from pathlib import Path

import cmdop

if len(sys.argv) != 5:
    sys.exit(__doc__)
computer, source, command, result = sys.argv[1], Path(sys.argv[2]), sys.argv[3], sys.argv[4]

with cmdop.connect() as client:
    box = client.machine(computer)
    folder = f"{box.sys.info().home}/cmdop-examples/build-{int(time.time())}"
    cmdop.upload_file(box, source, f"{folder}/{source.name}", mkdirs=True)
    print(f"sent {source.name} to {folder}")

    run = box.stream(command, cwd=folder, timeout_secs=600)
    for piece in run:
        print(piece.data, end="", flush=True)
    if run.result.exit_code != 0:
        print(f"the build failed; its folder stays: {folder}")
        raise SystemExit(1)

    built = box.fs.stat(path=f"{folder}/{result}")
    print(f"built {result}: {built.size} bytes in {run.result.duration_ms} ms")
    link = client.fs_share(machine=computer, path=built.path, expires="1h")

print(f"download within an hour, signed in to CMDOP: {link.url}")
