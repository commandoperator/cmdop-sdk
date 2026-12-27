// What did my agents and programs do today? One timeline over all your computers.
//
//   npx tsx activity.ts [hours]

import { connect } from "@cmdop/sdk";

const hours = Number(process.argv[2] ?? 24);
if (!Number.isInteger(hours)) {
  console.error("usage: npx tsx activity.ts [hours]");
  process.exit(1);
}
const since = Math.floor(Date.now() / 1000) - hours * 3600;

const clock = (seconds: number) => new Date(seconds * 1000).toISOString().slice(11, 16);

const client = connect();
try {
  const history = await client.history_search({ since, kind: ["tasks", "calls"], limit: 100 });
  const running = (await client.tasks_list()).tasks;

  const calls = (history.calls ?? []).map((call) => {
    const result = call.refused ? "refused" : (call.outcome ?? "running");
    return { at: call.started, line: `${call.machine_name}  ${call.author}  ${call.tool}  ${result}` };
  });
  const tasks = (history.tasks ?? []).map((task) => {
    const command = task.argv?.join(" ") || "(hidden)";
    const result = task.code == null ? task.state : `exit ${task.code}`;
    return { at: task.created, line: `${task.machine_name}  ${task.author}  $ ${command}  ${result}` };
  });

  const entries = [...calls, ...tasks].sort((a, b) => a.at - b.at || (a.line < b.line ? -1 : 1));
  for (const { at, line } of entries) console.log(`${clock(at)}  ${line}`);
  console.log(`${entries.length} entries in ${hours} hours (UTC), ${running.length} still running`);
} finally {
  await client.close();
}
