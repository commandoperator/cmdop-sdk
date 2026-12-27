// Run only what the owner approved: a function of a computer, without access to its commands or files.
//
//   npx tsx capability.ts                               lists the approved functions
//   npx tsx capability.ts <function> [JSON arguments]   runs one

import { CmdopError, connect } from "@cmdop/sdk";

const [name, json = "{}"] = process.argv.slice(2);

const client = connect();
try {
  if (name) {
    const args: Record<string, unknown> = JSON.parse(json);
    // It waits up to ten minutes, also when the function takes its time.
    console.log(JSON.stringify(await client.capability(name, args)));
  } else {
    for (const row of await client.capabilities_list()) {
      console.log(`${row.name} on ${row.machine}: ${row.description} (${row.state})`);
    }
  }
} catch (error) {
  if (!(error instanceof CmdopError) || error.code !== "capability_changed") throw error;
  // The program behind the function is not the one the owner approved. Trying again does not help.
  console.log(`${name} has changed; its owner has to approve it again`);
  process.exitCode = 1;
} finally {
  await client.close();
}
