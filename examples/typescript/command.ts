// Run a command on one of your computers and watch it live.
//
//   npx tsx command.ts <computer> [command]

import { connect } from "@cmdop/sdk";

const [computer, ...words] = process.argv.slice(2);
if (!computer) {
  console.error("usage: npx tsx command.ts <computer> [command]");
  process.exit(1);
}

const client = connect();
try {
  // Leaving the loop early, or Ctrl+C, stops the command on that computer too.
  const run = client.machine(computer).stream(words.join(" ") || "uname -a");
  for await (const piece of run) {
    const output = piece.stream === "stderr" ? process.stderr : process.stdout;
    output.write(piece.data);
  }

  const result = await run.result;
  const ended = result.exit_code == null ? "ended by a signal" : `exit ${result.exit_code}`;
  if (result.timed_out) console.error("--- stopped: it ran too long");
  else console.log(`--- ${ended}, ${result.duration_ms} ms`);
  process.exitCode = result.exit_code === 0 && !result.timed_out ? 0 : 1;
} finally {
  await client.close();
}
