// All your screens on one page. The pictures stay on this computer, in a new folder.
//
//   npx tsx screen-wall.ts [folder]

import { existsSync } from "node:fs";
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { CmdopError, connect } from "@cmdop/sdk";

const folder = process.argv[2] ?? "screen-wall";
if (existsSync(folder)) {
  console.error(`${folder} is already there; name a new folder`);
  process.exit(1);
}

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
  const screens = await Promise.all(
    machines.map(async ({ id, name, state }) => {
      if (state !== "online") return { name, problem: state };
      try {
        const { image } = await client.machine(id).screenshot();
        return { name, image };
      } catch (error) {
        if (!(error instanceof CmdopError)) throw error;
        // screen_locked, permission_missing, denied, or unknown_tool: no screen there
        return { name, problem: error.code };
      }
    }),
  );

  await mkdir(folder, { recursive: true });
  const tiles: string[] = [];
  for (const [index, { name, image, problem }] of screens.entries()) {
    const caption = `<figcaption>${escapeHtml(name)}</figcaption>`;
    if (!image) {
      console.log(`${name}: ${problem}`);
      tiles.push(`<figure><p>${problem}</p>${caption}</figure>`);
      continue;
    }
    // A number, not the computer's name: a name is somebody's text and no safe file name.
    const file = `${index + 1}.png`;
    await writeFile(join(folder, file), image.bytes);
    console.log(`${name}: ${file}, ${image.width}x${image.height}`);
    tiles.push(`<figure><img src=${file}>${caption}</figure>`);
  }

  const style = "body{display:grid;grid-template-columns:repeat(auto-fill,minmax(24rem,1fr))}img{width:100%}";
  const head = `<!doctype html><meta charset=utf-8><title>Screens</title><style>${style}</style>`;
  const page = join(folder, "index.html");
  await writeFile(page, `${head}\n${tiles.join("\n")}\n`);
  console.log(`open ${page}`);
} finally {
  await client.close();
}
