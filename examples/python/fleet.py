"""One page about all your computers, kept on one of them and opened by a link.

    python fleet.py <computer that keeps the page>
"""

import html
import sys
import time
from concurrent.futures import ThreadPoolExecutor

import cmdop

if len(sys.argv) != 2:
    sys.exit(__doc__)


def gb(count):
    return f"{count // 1_000_000_000} GB"


def gib(count):
    return f"{count // 2**30} GiB"


with cmdop.connect() as client:

    def look(machine):
        if machine.state != "online":
            return [machine.name, machine.state]
        try:
            info = client.machine(machine.id).sys.info()
        except cmdop.CmdopError as error:
            return [machine.name, error.code]
        disk = max(info.disks, key=lambda disk: disk.total, default=None)
        return [
            machine.name,
            info.os_version or info.os,
            f"{info.cpus} CPUs",
            f"{gib(info.memory_available)} of {gib(info.memory_total)} memory free",
            f"{gb(disk.available)} of {gb(disk.total)} disk free" if disk else "no disk",
        ]

    with ThreadPoolExecutor() as pool:
        rows = list(pool.map(look, client.machines_list()))
    for row in rows:
        print("  ".join(row))

    # A computer's name is somebody's text: escape it before it becomes a page.
    cells = "\n".join("<tr>" + "".join(f"<td>{html.escape(cell)}</td>" for cell in row) + "</tr>" for row in rows)
    page = f"<!doctype html><meta charset=utf-8><title>My computers</title>\n<h1>My computers</h1>\n<table>\n{cells}\n</table>\n"

    keeper = client.machine(sys.argv[1])
    path = f"{keeper.sys.info().home}/cmdop-examples/fleet-{int(time.time())}.html"
    saved = keeper.fs.write(path=path, data=page, create_only=True, mkdirs=True)
    print(f"saved: {saved.path}")
    link = client.fs_share(machine=sys.argv[1], path=saved.path, expires="1h")

print(f"open within an hour, signed in to CMDOP: {link.url}")
