# Ask the AI agent on that computer

See which agents are installed and put a question to one of them.

[TypeScript](../../examples/typescript/agents.ts) · [Python](../../examples/python/agents.py) · [Go](../../examples/go/agents/main.go) · [Rust](../../examples/rust/agents.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx agents.ts studio
python agents.py studio
go run ./agents studio
cargo run --bin agents -- studio
```

## What you see

```text
claude-code: Claude Code, ready
codex: Codex, signed out
```

Ask one of them, here in Python:

```sh
python agents.py studio claude-code 'What is a race condition, in one sentence?'
```

```text
claude-code: Two things happen at once and the result depends on which one is first.
```

## Access

- `read`: look: files, processes, system facts, and questions to the person there
- `agent`, only when you ask for it: prompt the AI agents installed there

## How it works

With only a computer, the program lists the agents installed there and touches nothing. With an agent and a question it
prompts that agent: it answers from the account it is signed in to on that computer, and that account pays for it.

`text_only` lets it answer in words, without tools. An answer that takes longer than four minutes goes on as a task; the
program prints its number and ends with 3.

An agent's answer is text from outside. Show it; do not run it.

## Go on

- `session` from an answer continues the same talk.
- `read_only` and a `cwd` let it read one project's folder, when that computer allows it.
