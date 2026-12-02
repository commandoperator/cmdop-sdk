// A command that outlives the wait: exec_run answers after wait_secs with a task, task_output reads the end.
// Requires EXAMPLES_EXEC=1 and CMDOP_MACHINE (a macOS or Linux machine on cmdop 0.1.31 or later).
import { connect, type TaskOutputOut } from "@cmdop/sdk";

const MARKER = "long command finished";
if (process.env.EXAMPLES_EXEC !== "1") throw new Error("opt_in_required: EXAMPLES_EXEC=1");
const target = process.env.CMDOP_MACHINE?.trim();
if (!target) throw new Error("explicit_machine_id_required");
const client = connect();
try {
  const rows = (await client.machines_list({})).filter((row) => row.id === target && row.state === "online");
  const row = rows[0];
  if (rows.length !== 1 || !row?.tools.includes("exec_run") || !["macos", "linux"].includes(row.os)) {
    throw new Error("target_unavailable_or_unsupported");
  }
  const box = client.machine(target);
  // Answer after 2 seconds; the command needs 6, so it goes on as a task (timeout_secs still bounds it).
  const first = await box.exec_run({ command: `sleep 6; echo '${MARKER}'`, wait_secs: 2, timeout_secs: 30 }, { deadline: 20_000 });
  if (!first.running || first.task == null) throw new Error("expected_running_task: the machine's cmdop may be older than 0.1.31");
  console.log(`still running after 2 s; task ${first.task}`);
  let out: TaskOutputOut | undefined;
  for (let i = 0; i < 30; i++) {
    await new Promise((resolve) => setTimeout(resolve, 1_000));
    out = await box.task_output({ task: first.task }, { deadline: 15_000 });
    if (!out.running) break;
  }
  if (!out || out.running) throw new Error("task_did_not_end");
  if (out.exit_code !== 0 || out.signal != null || !out.text.includes(MARKER)) throw new Error("task_not_successful");
  console.log(`task ${first.task} ended with exit code 0: ${MARKER}`);
} finally {
  await client.close();
}
