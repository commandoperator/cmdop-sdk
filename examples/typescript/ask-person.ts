// Ask whoever is at the computer, and go on with the answer. Needs CMDOP Desktop open on that computer.
//
//   npx tsx ask-person.ts <computer>

import { connect } from "@cmdop/sdk";

const [computer, ...extra] = process.argv.slice(2);
if (!computer || extra.length > 0) {
  console.error("usage: npx tsx ask-person.ts <computer>");
  process.exit(1);
}

const client = connect();
try {
  // The question stays on the screen for five minutes, and this call waits for it.
  const reply = await client.machine(computer).person.ask({
    question: "Which report would you like?",
    options: [
      { id: "week", label: "This week" },
      { id: "month", label: "This month" },
    ],
  });

  // An answer is a choice about this question only, never a permission: anybody at the screen may have pressed.
  if (reply.outcome === "answered") console.log(`chosen: ${reply.answer}`);
  else if (reply.outcome === "closed") console.log("no choice: the person said not now");
  else console.log("no choice: nobody answered");
} finally {
  await client.close();
}
