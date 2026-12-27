"""Put one file on several computers, each in ~/cmdop-examples.

    python send-file.py <file> <computer> [<computer> ...]
"""

import sys
from pathlib import Path

import cmdop

if len(sys.argv) < 3:
    sys.exit(__doc__)
source, computers = Path(sys.argv[1]), sys.argv[2:]
failed = False

with cmdop.connect() as client:
    for name in computers:
        box = client.machine(name)
        try:
            target = f"{box.sys.info().home}/cmdop-examples/{source.name}"
            # The file is only created: when one is there already, it stays and the upload is refused.
            sent = cmdop.upload_file(box, source, target, mkdirs=True)
            print(f"{name}: {sent.path}, {sent.size} bytes, checksum verified")
        except (cmdop.CmdopError, cmdop.CarrierError, cmdop.UploadError) as error:
            failed = True
            print(f"{name}: not sent")
            print(f"  {error.__cause__ or error}", file=sys.stderr)

raise SystemExit(1 if failed else 0)
