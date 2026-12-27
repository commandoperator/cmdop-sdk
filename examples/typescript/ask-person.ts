// Asks the person at a computer to choose, and goes on with the answer. Needs CMDOP Desktop open on that computer.
// The question stays for five minutes. An answer is a choice about this question only, never a permission.
import { connect } from "@cmdop/sdk";

const client = connect();
try {
  const box = client.machine(process.env.CMDOP_MACHINE!);
  const reply = await box.person.ask({
    question: "Which report would you like?",
    options: [{ id: "week", label: "This week" }, { id: "month", label: "This month" }],
  });
  if (reply.outcome === "answered") {
    if (reply.answer !== "week" && reply.answer !== "month") throw new Error("person_ask gave an answer that was not offered");
    console.log(`chosen: ${reply.answer}`);
  } else {
    // "closed" (Not now), "timeout", or a word that a newer computer sends
    console.log(`no choice: ${reply.outcome}`);
  }
} finally {
  await client.close();
}
