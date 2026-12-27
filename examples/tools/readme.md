# Examples

Small programs for jobs on your own computers. Each one is there in TypeScript, Python, Go and Rust, does the same and
prints the same, so read the language you know.

## Set up

1. [Install CMDOP](https://cmdop.ai/download) on a computer and bring it online on your page.
2. Create a token for your program on your page, under **Developers**. Start with `read`; each example says what it needs.
3. Tell your terminal where and who you are:

```sh
export CMDOP_URL="https://<workspace>.cmdop.dev"
export CMDOP_TOKEN="<your token>"
```

Then take your language:

| | Once | Your first program |
|---|---|---|
| TypeScript, Node 20 | `cd typescript && npm install` | `npx tsx hello.ts` |
| Python 3.10 | `cd python && pip install -r requirements.txt` | `python hello.py` |
| Go 1.26, beta | `cd go` | `go run ./hello` |
| Rust 1.88, beta | `cd rust` | `cargo run --bin hello` |

## Choose

A name opens its page: what you see, what it may touch, how it works. In brackets: access only for a part you ask for.

{{examples}}
## What you can rely on

- A computer is named by you. No example picks one by itself for something that changes it.
- Files are only created, in `~/cmdop-examples` on that computer, and every path is printed. Remove the folder when you
  are done. Only [cleanup](scenarios/cleanup.md) deletes, only old caches, and only with `--apply`.
- The words of other computers, their people and their agents are shown, never run.
- The exit code is 0 when it is done, 1 when it failed and 3 when the work still goes on.
  (`go run` makes every failure a 1; build the program to see the 3.)

Versions here: {{versions}}. The programs are checked against a stand-in server in every language: `python3 tools/check.py`
needs no token and no computer. How the SDK works: [documentation](../docs/README.md).
