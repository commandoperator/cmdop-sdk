"""Which of your computers has that file? Searches all that are online at the same time.

    python files.py <pattern> [folder]        for example: python files.py "*.pdf" Documents
"""

import sys
from concurrent.futures import ThreadPoolExecutor

import cmdop

if len(sys.argv) not in (2, 3):
    sys.exit(__doc__)
pattern, folder = sys.argv[1], sys.argv[2] if len(sys.argv) == 3 else "~"

with cmdop.connect() as client:

    def search(machine):
        if machine.state != "online":
            return machine.state
        try:
            return client.machine(machine.id).fs.search(root=folder, name=pattern, max_depth=6, limit=50)
        except cmdop.CmdopError as error:
            return error.code

    machines = client.machines_list()
    with ThreadPoolExecutor() as pool:
        answers = list(pool.map(search, machines))

files = 0
for machine, answer in zip(machines, answers):
    if isinstance(answer, str):
        print(f"{machine.name}: {answer}")
        continue
    for match in answer.matches:
        print(f"{machine.name}: {match.path} ({match.size} bytes)")
    files += len(answer.matches)
    if answer.truncated:
        print(f"{machine.name}: there may be more, the search stopped early")
print(f"{files} found")
