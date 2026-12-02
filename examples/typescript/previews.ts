// The previews the owner's machines offer, read through the server; no machine call.
// Needs a token the owner granted http ("Open your previews"); a read-only token is refused with `denied`.
import { connect } from "@cmdop/sdk";

const client = connect();
try {
  const previews = await client.previews_list({}, { deadline: 15_000 });
  console.log(`${previews.length} previews`);
  for (const p of previews) {
    if (!p.name || !p.url.startsWith("https://")) throw new Error("previews_list gave a preview without a name or address");
    const where = p.machine.name + (p.machine.online ? "" : ", offline");
    console.log(`  ${p.name}: port ${p.port} on ${where}, ${p.visibility}, ${p.signed_in} signed in`);
  }
  // client.preview_open({ name }) returns a one-time sign-in link for your own browser. It is a secret:
  // open it, never print or log it.
} finally {
  await client.close();
}
