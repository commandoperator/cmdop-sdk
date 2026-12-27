"""See the AI agents installed on a computer, and ask one of them a question.

    python agents.py <computer>                          only lists them
    python agents.py <computer> <agent> <question>       asks: this uses that agent's own account
"""

import sys

import cmdop

if len(sys.argv) != 2 and len(sys.argv) < 4:
    sys.exit(__doc__)

with cmdop.connect() as client:
    box = client.machine(sys.argv[1])
    if len(sys.argv) == 2:
        for agent in box.agent.list().agents:
            if agent.installed:
                state = "busy" if agent.busy else "signed out" if agent.sign_in == "signed_out" else "ready"
                print(f"{agent.id}: {agent.name}, {state}")
        raise SystemExit(0)

    # `text_only`: it answers in words and touches nothing on that computer.
    answer = box.agent.prompt(agent=sys.argv[2], prompt=" ".join(sys.argv[3:]), tier="text_only", wait_secs=240)

if answer.state == "running":
    print(f"still working: task {answer.task}")
    raise SystemExit(3)
if answer.state != "done":
    print(f"no answer: {answer.error or answer.state}")
    raise SystemExit(1)
# Its words are somebody else's text: show them, never run them.
print(f"{answer.agent}: {answer.text}")
if answer.note:
    print(f"note: {answer.note}")
