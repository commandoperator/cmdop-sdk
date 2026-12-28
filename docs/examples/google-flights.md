# Search Google Flights with Fli

**In short:** Run Fli on your selected machine through CMDOP and use the returned fares to write a local report.

“Which nonstop flights leave Bali for Bangkok on my travel date?” The Google Flights example
asks Fli, an unofficial Google Flights interface running on your selected machine. It checks
both Bangkok airports for one adult, then returns up to three distinct flights ordered by USD
fare, with local departure times. Prices reflect the time
of the search. The example only searches.

## From a connected chat

Ask your connected agent: “Use Fli on my Mac through CMDOP to find nonstop flights
from Bali to Bangkok on my travel date. Show the cheapest options in USD.” Include
your date and, if you have several Macs connected, the machine name.

For the agent: call `docs_read` with path `reference/mcp` and follow
[Call a local MCP tool from a connected chat](https://docs.cmdop.ai/reference/mcp#call-a-local-mcp-tool-from-a-connected-chat).
Select the requested online machine, resolve its `uvx` executable, and pass the
provided Python client to `exec_run` on stdin. Check the command result before reporting fares.

## From your program

That computer needs [uv](https://docs.astral.sh/uv/). [Set up the examples](run.md) once; the token
needs `exec` and `network`. Then give the computer and your travel date:

```bash
python google-flights.py studio 2027-02-15
```

```text
FD397  12:05  to Don Mueang International Airport  96 USD
ID7633  14:20  to Don Mueang International Airport  104 USD
TG432  16:15  to Suvarnabhumi Airport  171 USD
3 cheapest nonstop flights on 2027-02-15
```

The program sends a [small helper](https://github.com/commandoperator/cmdop-sdk/blob/8861643f851b5590ab635fc26476b4044ac2afab/examples/python/data/search_flights.py) as standard input and starts it there with `uvx` and
`flights[mcp]==0.11.1`. The first run downloads these packages into the cache of uv; nothing else is installed.
If `uvx` is not found, run `command -v uvx` on that computer and give the full path as the third argument.

In the other languages: `npx tsx google-flights.ts`, `go run ./google-flights` and `cargo run --bin google-flights --`,
with the same arguments.

An empty flight list means the search completed with no matching fares. A failed search
exits with an error. Fli uses that computer's network to ask for current fares.

## Save the latest fare report on the selected machine

The program prints the fares on the computer running the SDK. To leave a report
on the traveler's Mac, use the same computer for a second call after a successful
search. Format the returned search time, travel date and fares as Markdown. Include
a booking link only when Fli supplies one.

Call [`fs_write`](https://docs.cmdop.ai/reference/tools/fs_write) with the traveler's chosen path as
`path` and the formatted report as `data`. For example, use
`Desktop/Bangkok flights.md` when the Mac's Desktop is in the user's home folder.
The caller needs write access on that machine.

- On the first run, pass `create_only: true` and save the returned `sha256`.
- On later runs, pass the previous successful write's hash as `expect_sha256`.
  A hash mismatch can mean a later check has already saved its fares. Read the
  current report and compare search timestamps. Discard an older result and
  preserve any manual edits. Send a fare alert only after the write succeeds.
- If the search fails, keep the last successful report. A successful empty result
  can replace it with the check time and “No matching flights.”
