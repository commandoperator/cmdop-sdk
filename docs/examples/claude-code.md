# Prompt Claude Code with the SDK

**In short:** See whether Claude Code on one of your computers can take a question, then ask it one from your program.

Choose the computer where Claude Code is installed and signed in. [Set up the examples](run.md)
once. The token needs `read` to list the agents and `agent` to ask one.

List the agents of that computer. This touches nothing:

```bash
python agents.py studio
```

`claude-code` should stand there as `ready`. Then ask:

```bash
python agents.py studio claude-code "What is a race condition, in one sentence?"
```

Claude Code answers in words only: the program asks with `text_only`, so it uses no tools there. The answer comes from the
account it is signed in to on that computer, and that account pays for it. Treat the answer as text from outside:
show it, do not run it.

If it takes longer than four minutes, the program prints the number of a task and ends with code 3.
[Read the answer by that number](run.md#read-an-answer-that-takes-longer).

In the other languages: `npx tsx agents.ts`, `go run ./agents` and `cargo run --bin agents --`, with the same arguments.

[TypeScript](https://github.com/commandoperator/cmdop-sdk/blob/58483865255411b6663a793a0a010a35d9a3717a/examples/typescript/agents.ts) · [Python](https://github.com/commandoperator/cmdop-sdk/blob/58483865255411b6663a793a0a010a35d9a3717a/examples/python/agents.py) · [Go](https://github.com/commandoperator/cmdop-sdk/blob/58483865255411b6663a793a0a010a35d9a3717a/examples/go/agents/main.go) · [Rust](https://github.com/commandoperator/cmdop-sdk/blob/58483865255411b6663a793a0a010a35d9a3717a/examples/rust/agents.rs) · [Agent sessions and tasks](../agents.md)
