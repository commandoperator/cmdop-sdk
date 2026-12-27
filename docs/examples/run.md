# Run the SDK examples

**In short:** Clone the public repository, set two variables, and start a program with the name of your computer.

There are 15 small programs. Each one is there in TypeScript, Python, Go and Rust, does the same and prints
the same. The Go and Rust packages are in beta.

## Run the executable examples

1. Follow the [quickstart](../quickstart.md) to bring a computer online and make a token for your program.
   Start with `read`; the [catalog](catalog.md) says what each example needs.
2. Get the examples:

   ```bash
   git clone https://github.com/commandoperator/cmdop-sdk.git
   cd cmdop-sdk/examples
   ```

3. Set `CMDOP_URL` to your workspace URL and `CMDOP_TOKEN` to the token. No other variable is read. Keep the
   token out of source files and logs.
4. Take your language, once:

   | Language | Once | First program |
   |---|---|---|
   | TypeScript, Node.js 20+ | `cd typescript && npm install` | `npx tsx hello.ts` |
   | Python 3.10+ | `cd python && pip install -r requirements.txt` | `python hello.py` |
   | Go 1.26, beta | `cd go` | `go run ./hello` |
   | Rust 1.88, beta | `cd rust` | `cargo run --bin hello` |

### Expected result

`hello` lists your computers with their state and system, the ones that are switched off too:

```text
studio online macos aarch64
box online linux x86_64
attic offline linux aarch64
```

## Choose a program

Run any of them the same way: `npx tsx <id>.ts`, `python <id>.py`, `go run ./<id>` or `cargo run --bin <id> --`,
then its arguments. Where a program works on one computer, that computer is the first argument, by name or id.

The [catalog](catalog.md) lists all 15 with what each one does, its source in four languages and the
access it needs.

## How they end

| Exit code | Meaning |
|---|---|
| 0 | It is done |
| 1 | It failed; the message says why |
| 3 | The work still goes on as a task on that computer; keep the number it prints |

`go run` turns every failure into 1. Build the program to see the 3.

New files go to `~/cmdop-examples` on that computer, and every path is printed. Only `cleanup` deletes, only old
caches, and only with `--apply`.

## Read an answer that takes longer

An agent that needs more than four minutes goes on as a task on that computer. The program prints
`still working: task 15`, with your number, and ends with code 3. Do not ask again: read that task.

From a connected MCP chat, ask: "On the same machine, call `task_output` for task 15. Tell me whether it
is still running and what text is available." In Python, with the computer and the number as arguments:

```python
import sys
import cmdop

with cmdop.connect() as client:
    output = client.machine(sys.argv[1]).task.output(task=int(sys.argv[2]))
    print("Running" if output.running else "Finished")
    print(output.text)
```

In TypeScript:

```typescript
import { connect } from "@cmdop/sdk";

const [computer, number] = process.argv.slice(2);
const task = Number(number);
if (!computer || !Number.isSafeInteger(task) || task < 1) {
  throw new Error("Give the computer and the number of the task.");
}

const client = connect();
try {
  const output = await client.machine(computer).task.output({ task });
  console.log(output.running ? "Running" : "Finished");
  console.log(output.text);
} finally {
  await client.close();
}
```

While `running` is true, read the same task again, even when some text is already there.
