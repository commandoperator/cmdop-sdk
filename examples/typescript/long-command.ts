// Start a long command, close the laptop, come back for the result.
//
//   npx tsx long-command.ts start <computer> <command>
//   npx tsx long-command.ts follow <computer> <task>

import { setTimeout as sleep } from "node:timers/promises";
import { connect, type Machine } from "@cmdop/sdk";

const [action, computer, ...rest] = process.argv.slice(2);
const known = action === "start" || (action === "follow" && Number.isInteger(Number(rest[0])));
if (!known || !computer || rest.length === 0) {
  console.error("usage: npx tsx long-command.ts start <computer> <command>");
  console.error("       npx tsx long-command.ts follow <computer> <task>");
  process.exit(1);
}

// Prints the last line of the task's output whenever it changes. Returns the exit code when the task has ended.
async function follow(box: Machine, task: number) {
  let shown = "";
  while (true) {
    const now = await box.task.output({ task, lines: 20 });
    const last = now.text.split("\n").findLast((line) => line.trim()) ?? "";
    if (last !== shown) console.log(last);
    shown = last;
    if (!now.running) return now.exit_code;
    await sleep(2_000);
  }
}

const client = connect();
try {
  const box = client.machine(computer);
  if (action === "start") {
    const { home } = await box.sys.info({});
    // The task belongs to that computer now. This program may end, and so may its network.
    const { task } = await box.task.start({ command: rest.join(" "), cwd: home });
    console.log(`started: task ${task} on ${computer}`);
    console.log(`come back with: follow ${computer} ${task}`);
  } else {
    const exitCode = await follow(box, Number(rest[0]));
    console.log(exitCode == null ? "--- ended by a signal" : `--- exit ${exitCode}`);
    process.exitCode = exitCode === 0 ? 0 : 1;
  }
} finally {
  await client.close();
}
