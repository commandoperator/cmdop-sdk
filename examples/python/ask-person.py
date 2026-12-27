"""Asks the person at a computer to choose, and goes on with the answer. Needs CMDOP Desktop open on that computer.
The question stays for five minutes. An answer is a choice about this question only, never a permission."""

import os

import cmdop

with cmdop.connect() as client:
    box = client.machine(os.environ["CMDOP_MACHINE"])
    reply = box.person.ask(
        question="Which report would you like?",
        options=[{"id": "week", "label": "This week"}, {"id": "month", "label": "This month"}],
    )
    if reply.outcome == "answered":
        if reply.answer not in ("week", "month"):
            raise SystemExit("person_ask gave an answer that was not offered")
        print(f"chosen: {reply.answer}")
    else:  # "closed" (Not now), "timeout", or a word that a newer computer sends
        print(f"no choice: {reply.outcome}")
