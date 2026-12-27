// Run one command on every computer that is online: a small test matrix on your own hardware.
//
//   npx tsx check-everywhere.ts <program> [arguments]
//   for example: npx tsx check-everywhere.ts git --version

import { CmdopError, connect } from "@cmdop/sdk";

const argv = process.argv.slice(2);
if (argv.length === 0) {
  console.error("usage: npx tsx check-everywhere.ts <program> [arguments]");
  process.exit(1);
}

const client = connect();
try {
  const machines = await client.machines_list();
  const answers = await Promise.all(
    machines.map(async (machine) => {
      if (machine.state !== "online") return { machine, verdict: "not run", said: machine.state };
      try {
        // `argv` runs the program itself: no shell, so nothing in the arguments is interpreted.
        const result = await client.machine(machine.id).exec_run({ argv, timeout_secs: 60 });
        return result.exit_code === 0
          ? { machine, verdict: "ok", said: result.stdout.trim().split("\n").at(0) }
          : { machine, verdict: "FAILED", said: result.stderr.trim().split("\n").at(-1) };
      } catch (error) {
        if (!(error instanceof CmdopError)) throw error;
        return { machine, verdict: "not run", said: error.code };
      }
    }),
  );

  for (const { machine, verdict, said } of answers) {
    console.log(`${verdict}  ${machine.name} (${machine.os} ${machine.arch}): ${said}`);
  }
  const count = (verdict: string) => answers.filter((answer) => answer.verdict === verdict).length;
  const passed = count("ok");
  const failed = count("FAILED");
  console.log(`${passed} passed, ${failed} failed, ${count("not run")} not run`);
  process.exitCode = passed > 0 && failed === 0 ? 0 : 1;
} finally {
  await client.close();
}
