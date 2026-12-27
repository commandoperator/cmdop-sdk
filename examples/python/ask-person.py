"""Ask whoever is at the computer, and go on with the answer. Needs CMDOP Desktop open on that computer.

    python ask-person.py <computer>
"""

import sys

import cmdop

if len(sys.argv) != 2:
    sys.exit(__doc__)

with cmdop.connect() as client:
    # The question stays on the screen for five minutes, and this call waits for it.
    reply = client.machine(sys.argv[1]).person.ask(
        question="Which report would you like?",
        options=[{"id": "week", "label": "This week"}, {"id": "month", "label": "This month"}],
    )

# An answer is a choice about this question only, never a permission: anybody at the screen may have pressed.
if reply.outcome == "answered":
    print(f"chosen: {reply.answer}")
elif reply.outcome == "closed":
    print("no choice: the person said not now")
else:
    print("no choice: nobody answered")
