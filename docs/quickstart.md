# SDK quickstart

List your computers and read what CMDOP knows about each before enabling command execution.

**In short:** Install the package of your language (or use curl), set `CMDOP_URL` and `CMDOP_TOKEN`, then call `machines()` and `info()`.

## Before you start

[Install CMDOP](https://cmdop.ai/download) on a macOS or Linux computer and bring it online on your page.
Create a dedicated agent token with the `read` risk class: **Developers** on your page.
The language package connects to the machine program; it does not install that program.

Set `CMDOP_URL` to `https://<workspace>.cmdop.dev` and supply `CMDOP_TOKEN` through your
shell environment or secret manager. See [authentication](authentication.md).

## TypeScript: first read

Requires Node.js 20+ and the `read` risk class.

```bash
npm install @cmdop/sdk
```

Save this as `cmdop-hello.mts`. The `.mts` ending makes it a module, so the top-level `await` works in a
folder where `npm install` has just created a `package.json`.

```ts
import { connect } from "@cmdop/sdk";

const client = connect();
try {
  for (const machine of await client.machines()) {
    const info = await client.machine(machine.id).info();
    console.log(info.name, info.state, info.os, info.arch);
  }
} finally {
  await client.close();
}
```

```bash
npx tsx cmdop-hello.mts
```

## Python: first read

Requires Python 3.10+ and the `read` risk class.

Install into its own folder: a system Python from Homebrew or Debian refuses a bare `pip install`.

```bash
python3 -m venv cmdop-env && cmdop-env/bin/pip install cmdop
```

Save this as `cmdop_hello.py`:

```python
import cmdop

with cmdop.connect() as client:
    for machine in client.machines():
        info = client.machine(machine["id"]).info()
        print(info.name, info.state, info.os, info.arch)
```

```bash
cmdop-env/bin/python cmdop_hello.py
```

Both programs print the name, state, OS and architecture of each of your computers, an offline one too, for example:

```text
studio online macos aarch64
home-server offline linux x86_64
```

## Go and Rust, in beta

The same first program, with the commands to run it: [Go](go.md#first-program) and
[Rust](rust.md#first-program).

## curl: first read

No package needed. The first request lists your computers; the second reads one. The token goes to curl
on standard input, so it never appears in the process list.

```bash
printf 'Authorization: Bearer %s\n' "$CMDOP_TOKEN" |
  curl -s "$CMDOP_URL/api/v1/machines" -H @- -H 'x-cmdop: 1'
echo
printf 'Authorization: Bearer %s\n' "$CMDOP_TOKEN" |
  curl -s "$CMDOP_URL/api/v1/call" -H @- -H 'x-cmdop: 1' \
  -H 'content-type: application/json' \
  -d '{"machine":"<name>","tool":"sys_info","args":{}}'
echo
```

Replace `<name>` with a computer name from the first answer. The server refuses a call without a name while
more than one computer is online. See [POST /api/v1/call](https://docs.cmdop.ai/reference/http/post-call).

Your values depend on the selected computer. `info()` tells more:
[everything about one computer](machines-and-tools.md#everything-about-one-computer).

## Next

[TypeScript](typescript.md) · [Python](python.md) · [Go](go.md) · [Rust](rust.md) ·
[Machines and tools](machines-and-tools.md) ·
[Commands and tasks](commands-and-tasks.md)
