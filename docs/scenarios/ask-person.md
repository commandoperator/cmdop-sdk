# Ask whoever is at the computer

Put a question on a real screen and go on with the answer.

[TypeScript](../../examples/typescript/ask-person.ts) · [Python](../../examples/python/ask-person.py) · [Go](../../examples/go/ask-person/main.go) · [Rust](../../examples/rust/ask-person.rs)

## Run it

[Set up a computer and a token](../../examples/README.md#set-up) once. Then, in the folder of your language:

```sh
npx tsx ask-person.ts studio
python ask-person.py studio
go run ./ask-person studio
cargo run --bin ask-person -- studio
```

## What you see

```text
chosen: week
```

## Access

- `read`: look: files, processes, system facts, and questions to the person there

## How it works

A small panel appears on the screen of that computer, with your words and your buttons, and always a way out. It stays for
five minutes and the call waits for it. "Not now" and no answer are ordinary results.

CMDOP Desktop has to be open there. A locked screen refuses the question with `screen_locked`.

**An answer is a choice, not a permission.** Whoever sits at the computer may have pressed. Use it to decide between things
your program may do anyway; [cleanup](cleanup.md) shows how.

## Go on

- Two to four options are possible. Without `question` and `options`, `text` alone just says something.
