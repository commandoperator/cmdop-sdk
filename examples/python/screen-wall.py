"""All your screens on one page. The pictures stay on this computer, in a new folder.

    python screen-wall.py [folder]
"""

import html
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import cmdop

folder = Path(sys.argv[1] if len(sys.argv) > 1 else "screen-wall")
if folder.exists():
    sys.exit(f"{folder} is already there; name a new folder")

with cmdop.connect() as client:

    def look(machine):
        if machine.state != "online":
            return machine.state
        try:
            return client.machine(machine.id).screenshot().image
        except cmdop.CmdopError as error:
            return error.code  # screen_locked, permission_missing, denied, or unknown_tool: no screen there

    machines = client.machines_list()
    with ThreadPoolExecutor() as pool:
        pictures = list(pool.map(look, machines))

folder.mkdir(parents=True)
tiles = []
for number, (machine, picture) in enumerate(zip(machines, pictures), start=1):
    if isinstance(picture, str):
        print(f"{machine.name}: {picture}")
        tiles.append(f"<figure><p>{picture}</p><figcaption>{html.escape(machine.name)}</figcaption></figure>")
        continue
    # A number, not the computer's name: a name is somebody's text and no safe file name.
    (folder / f"{number}.png").write_bytes(picture.data)
    print(f"{machine.name}: {number}.png, {picture.width}x{picture.height}")
    tiles.append(f"<figure><img src={number}.png><figcaption>{html.escape(machine.name)}</figcaption></figure>")

style = "body{display:grid;grid-template-columns:repeat(auto-fill,minmax(24rem,1fr))}img{width:100%}"
page = f"<!doctype html><meta charset=utf-8><title>Screens</title><style>{style}</style>\n" + "\n".join(tiles) + "\n"
(folder / "index.html").write_text(page, encoding="utf-8")
print(f"open {folder}/index.html")
