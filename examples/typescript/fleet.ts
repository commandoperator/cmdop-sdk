// One page about all your computers, kept on one of them and opened by a link.
//
//   npx tsx fleet.ts <computer that keeps the page>

import { CmdopError, connect } from "@cmdop/sdk";

const [computer, ...extra] = process.argv.slice(2);
if (!computer || extra.length > 0) {
  console.error("usage: npx tsx fleet.ts <computer that keeps the page>");
  process.exit(1);
}

const gb = (bytes: number) => `${Math.floor(bytes / 1_000_000_000)} GB`;
const gib = (bytes: number) => `${Math.floor(bytes / 2 ** 30)} GiB`;

const escapeHtml = (text: string) =>
  text
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;")
    .replaceAll("'", "&#x27;");

const client = connect();
try {
  const machines = await client.machines_list();
  const rows = await Promise.all(
    machines.map(async ({ id, name, state }) => {
      if (state !== "online") return [name, state];
      try {
        const info = await client.machine(id).sys.info({});
        const [disk] = info.disks.toSorted((a, b) => b.total - a.total); // the largest one
        return [
          name,
          info.os_version || info.os,
          `${info.cpus} CPUs`,
          `${gib(info.memory_available)} of ${gib(info.memory_total)} memory free`,
          disk ? `${gb(disk.available)} of ${gb(disk.total)} disk free` : "no disk",
        ];
      } catch (error) {
        if (!(error instanceof CmdopError)) throw error;
        return [name, error.code];
      }
    }),
  );
  for (const row of rows) console.log(row.join("  "));

  // A computer's name is somebody's text: escape it before it becomes a page.
  const cells = rows.map((row) => `<tr>${row.map((cell) => `<td>${escapeHtml(cell)}</td>`).join("")}</tr>`).join("\n");
  const page = `<!doctype html><meta charset=utf-8><title>My computers</title>
<h1>My computers</h1>
<table>
${cells}
</table>
`;

  const keeper = client.machine(computer);
  const { home } = await keeper.sys.info({});
  const path = `${home}/cmdop-examples/fleet-${Math.floor(Date.now() / 1000)}.html`;
  const saved = await keeper.fs.write({ path, data: page, create_only: true, mkdirs: true });
  console.log(`saved: ${saved.path}`);
  const link = await client.fs_share({ machine: computer, path: saved.path, expires: "1h" });
  console.log(`open within an hour, signed in to CMDOP: ${link.url}`);
} finally {
  await client.close();
}
