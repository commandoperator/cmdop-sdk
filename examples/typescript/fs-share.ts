// One file of a computer as a link the user opens on their CMDOP page (audio and video play there).
// Requires EXAMPLES_WRITE=1 (the server keeps the link) and CMDOP_MACHINE (a macOS or Linux machine);
// the token needs read on that machine. The link asks the owner to sign in; it is not a secret.
import { connect } from "@cmdop/sdk";

const HOSTS: Record<string, string> = { macos: "/private/etc/hosts", linux: "/etc/hosts" };
if (process.env.EXAMPLES_WRITE !== "1") throw new Error("opt_in_required: EXAMPLES_WRITE=1");
const target = process.env.CMDOP_MACHINE?.trim();
if (!target) throw new Error("explicit_machine_id_required");
const client = connect();
try {
  const rows = (await client.machines_list({})).filter((row) => row.id === target && row.state === "online");
  const path = rows[0] ? HOSTS[rows[0].os] : undefined;
  if (rows.length !== 1 || !path) throw new Error("target_unavailable_or_unsupported");
  const shared = await client.fs_share({ machine: target, path, expires: "1h" }, { deadline: 20_000 });
  const left = shared.expires_at - Date.now() / 1000;
  if (!shared.url.startsWith("https://") || shared.name !== "hosts" || shared.size <= 0 || !(left > 0 && left <= 3700)) {
    throw new Error("unexpected_share");
  }
  console.log(`${shared.name} (${shared.size} bytes, ${shared.type}) for about ${Math.round(left / 60)} min: ${shared.url}`);
} finally {
  await client.close();
}
