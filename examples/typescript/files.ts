// Which of your computers has that file? Searches all that are online at the same time.
//
//   npx tsx files.ts <pattern> [folder]        for example: npx tsx files.ts "*.pdf" Documents

import { CmdopError, connect } from "@cmdop/sdk";

const [pattern, folder = "~", ...extra] = process.argv.slice(2);
if (!pattern || extra.length > 0) {
  console.error("usage: npx tsx files.ts <pattern> [folder]");
  process.exit(1);
}

const client = connect();
try {
  const machines = await client.machines_list();
  const answers = await Promise.all(
    machines.map(async ({ id, name, state }) => {
      if (state !== "online") return { name, problem: state };
      try {
        const found = await client.machine(id).fs.search({ root: folder, name: pattern, max_depth: 6, limit: 50 });
        return { name, found };
      } catch (error) {
        if (!(error instanceof CmdopError)) throw error;
        return { name, problem: error.code };
      }
    }),
  );

  let files = 0;
  for (const { name, found, problem } of answers) {
    if (!found) {
      console.log(`${name}: ${problem}`);
      continue;
    }
    for (const match of found.matches) console.log(`${name}: ${match.path} (${match.size} bytes)`);
    files += found.matches.length;
    if (found.truncated) console.log(`${name}: there may be more, the search stopped early`);
  }
  console.log(`${files} found`);
} finally {
  await client.close();
}
