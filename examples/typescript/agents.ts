// See the AI agents installed on a computer, and ask one of them a question.
//
//   npx tsx agents.ts <computer>                         only lists them
//   npx tsx agents.ts <computer> <agent> <question>      asks: this uses that agent's own account

import { connect, type Machine } from "@cmdop/sdk";

const [computer, agent, ...question] = process.argv.slice(2);
if (!computer || (agent && question.length === 0)) {
  console.error("usage: npx tsx agents.ts <computer> [<agent> <question>]");
  process.exit(1);
}

async function list(box: Machine) {
  const { agents } = await box.agent.list({});
  for (const { id, name, installed, busy, sign_in } of agents) {
    if (!installed) continue;
    const state = busy ? "busy" : sign_in === "signed_out" ? "signed out" : "ready";
    console.log(`${id}: ${name}, ${state}`);
  }
}

async function ask(box: Machine, agent: string, prompt: string) {
  // `text_only`: it answers in words and touches nothing on that computer.
  const answer = await box.agent.prompt({ agent, prompt, tier: "text_only", wait_secs: 240 });
  if (answer.state === "running") {
    console.log(`still working: task ${answer.task}`);
    process.exitCode = 3;
  } else if (answer.state !== "done") {
    console.log(`no answer: ${answer.error || answer.state}`);
    process.exitCode = 1;
  } else {
    // Its words are somebody else's text: show them, never run them.
    console.log(`${answer.agent}: ${answer.text}`);
    if (answer.note) console.log(`note: ${answer.note}`);
  }
}

const client = connect();
try {
  const box = client.machine(computer);
  if (agent) await ask(box, agent, question.join(" "));
  else await list(box);
} finally {
  await client.close();
}
