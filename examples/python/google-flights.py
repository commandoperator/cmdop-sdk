"""Find nonstop flights from Bali to Bangkok with a tool that runs on your computer.

    python google-flights.py <computer> <YYYY-MM-DD> [path of uvx on that computer]
"""

import json
import sys
from pathlib import Path

import cmdop

if len(sys.argv) not in (3, 4):
    sys.exit(__doc__)
computer, date, uvx = sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) == 4 else "uvx"

# The helper goes in as standard input: nothing is written to that computer but uv's own cache.
helper = (Path(__file__).parent.parent / "shared" / "search_flights.py").read_text(encoding="utf-8")
with cmdop.connect() as client:
    result = client.machine(computer).exec_run(
        argv=[uvx, "--from", "flights[mcp]==0.11.1", "python", "-", date], stdin=helper, timeout_secs=120
    )
if result.exit_code != 0:
    print(result.stderr, file=sys.stderr)
    print("the search did not work on that computer")
    raise SystemExit(1)

flights = json.loads(result.stdout)["flights"]
for flight in flights:
    print(f"{flight['flight']}  {flight['departure'][11:16]}  to {flight['arrival_airport']}  {flight['price']:.0f} {flight['currency']}")
print(f"{len(flights)} cheapest nonstop flights on {date}")
