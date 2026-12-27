# Installed AI agents

Ask supported AI agent programs installed on a computer through one set of machine methods.

**In short:** Call `box.agent.list`, then `box.agent.prompt`; keep its `session` for follow-up prompts and its `task` for longer runs.

## Prerequisites

The token needs `read` to list the agents and `agent` to prompt one, and the machine needs its agent configuration.
These calls use the installed program's authentication and available tier.
The public tiers are `text_only` and `read_only`: do not expect these prompts to edit files
or execute commands. See [Ask an agent](https://docs.cmdop.ai/guides/ask-an-agent) for setup.

## TypeScript

```ts
console.log((await box.agent.list({})).agents.map((agent) => agent.id));
const answer = await box.agent.prompt({
  prompt: "Explain the difference between a command and a persistent task.",
});
console.log(answer.state, answer.text);
if (answer.state === "done" && answer.session) {
  const follow = await box.agent.prompt({
    prompt: "Give one example of each.",
    session: answer.session,
  });
  console.log(follow.text);
}
```

## Python

```python
print([agent.id for agent in box.agent.list().agents])
answer = box.agent.prompt(
    prompt="Explain the difference between a command and a persistent task."
)
print(answer.state, answer.text)
if answer.state == "done" and answer.session:
    follow = box.agent.prompt(prompt="Give one example of each.", session=answer.session)
    print(follow.text)
```

The answer contains a state, task id and, when available, text and a session.
A `running` state means the answer is not finished: use `task.output` to follow it and
`agent.cancel` to stop it. Do not print an absent `text` as a successful final answer.

The whole program in four languages: [Ask the AI agent on that computer](https://github.com/commandoperator/cmdop-sdk/blob/006245ae833154f96d82caba5db782524cd8dee2/examples/scenarios/agents.md).

## Find an existing session

[`agent_sessions`](https://docs.cmdop.ai/reference/tools/agent_sessions) lists recent sessions, newest first. With `find` it
picks those that match a session id, name, branch, group or a word of the title; this search and the
personal labels need the `agent` class.

```ts
const { sessions } = await box.agent.sessions({ find: "billing" });
```

```python
sessions = box.agent.sessions(find="billing").sessions
```

Pass the chosen session's id to `box.agent.prompt` as `session`. The
[guide](https://docs.cmdop.ai/guides/ask-an-agent#find-an-existing-session) explains matching order and how to choose safely.

## Errors

[`ambiguous`](https://docs.cmdop.ai/reference/errors/ambiguous) means a session name matched more than one
session and no run started. Choose a specific session id before retrying.

[tool_refused](https://docs.cmdop.ai/reference/errors/tool_refused) means the requested action was refused.
[sandbox_unavailable](https://docs.cmdop.ai/reference/errors/sandbox_unavailable) means the required confinement is
unavailable; follow the tool's guidance rather than attempting a different tier automatically.

[SDK](README.md) · [Agent prompt reference](https://docs.cmdop.ai/reference/tools/agent_prompt)
