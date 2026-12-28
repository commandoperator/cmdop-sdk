# Find flights with a tool that runs at home

Run an MCP server on your own computer and use its answer.

[TypeScript](../../examples/typescript/google-flights.ts) · [Python](../../examples/python/google-flights.py) · [Go](../../examples/go/google-flights/main.go) · [Rust](../../examples/rust/google-flights.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx google-flights.ts studio 2027-02-15
python google-flights.py studio 2027-02-15
go run ./google-flights studio 2027-02-15
cargo run --bin google-flights -- studio 2027-02-15
```

## What you see

```text
FD397  12:05  to Don Mueang International Airport  96 USD
ID7633  14:20  to Don Mueang International Airport  104 USD
TG432  16:15  to Suvarnabhumi Airport  171 USD
3 cheapest nonstop flights on 2027-02-15
```

## Access

- `exec`: run commands
- `network`: reach the network from that computer

## How it works

The search runs on your own computer: a small helper goes in as standard input, starts the open-source flight server
[Fli](https://github.com/punitarani/fli) there through `uv`, asks it once and prints the three cheapest fares as JSON. Your
program reads that. Nothing is installed but uv's own cache; the first run downloads the packages.

That computer needs [uv](https://docs.astral.sh/uv/). When `uvx` is not found, give its full path as the third argument.

Fares are what Google Flights shows at that moment. Fli is somebody else's project and may change.

## Go on

- [The helper](../../examples/python/data/search_flights.py) checks every field before it prints. Do the same with any tool whose answer you use.
- Approve it as a function, and your program needs no `exec`: [capability](capability.md).
