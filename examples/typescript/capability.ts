// Run one function the owner of a machine approved and granted to this token, such as a tool of a local MCP server.
// Requires EXAMPLES_EXEC=1 (the function is the owner's program), CMDOP_MACHINE and CMDOP_CAPABILITY, its name;
// CMDOP_CAPABILITY_ARGS holds its arguments as a JSON object. The token needs no exec, only the grant of this function.
import { CmdopError, connect } from "@cmdop/sdk";

if (process.env.EXAMPLES_EXEC !== "1") throw new Error("opt_in_required: EXAMPLES_EXEC=1");
const machine = process.env.CMDOP_MACHINE?.trim();
const name = process.env.CMDOP_CAPABILITY?.trim();
if (!machine || !name) throw new Error("explicit_machine_id_and_capability_required");
const args = JSON.parse(process.env.CMDOP_CAPABILITY_ARGS || "{}") as Record<string, unknown>;
const client = connect();
try {
  const granted = await client.capabilities_list({ machine });
  if (!granted.some((row) => row.name === name)) throw new Error("not_granted_or_machine_offline");
  console.log(JSON.stringify(await client.capability(name, args, { machine })));
} catch (error) {
  // The owner approves it again on the machine; a retry does not help.
  if (!(error instanceof CmdopError) || error.code !== "capability_changed") throw error;
  console.error(error.message);
  process.exitCode = 1;
} finally {
  await client.close();
}
