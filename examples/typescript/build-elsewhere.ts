// Send a source file to the strong computer, build it there, get a link to the result.
//
//   npx tsx build-elsewhere.ts <computer> <file> <build command> <result file>
//   for example: npx tsx build-elsewhere.ts studio main.c "cc -O2 -o hello main.c" hello

import { basename } from "node:path";
import { connect, uploadFile } from "@cmdop/sdk";

const [computer, source, command, result, ...extra] = process.argv.slice(2);
if (!computer || !source || !command || !result || extra.length > 0) {
  console.error("usage: npx tsx build-elsewhere.ts <computer> <file> <build command> <result file>");
  process.exit(1);
}

const client = connect();
try {
  const box = client.machine(computer);
  const { home } = await box.sys.info({});
  const folder = `${home}/cmdop-examples/build-${Math.floor(Date.now() / 1000)}`;
  const name = basename(source);
  await uploadFile(box, source, `${folder}/${name}`, { mkdirs: true });
  console.log(`sent ${name} to ${folder}`);

  // The build's log is one text here: its warnings and errors go to the same output.
  const run = box.stream(command, { cwd: folder, timeout_secs: 600 });
  for await (const piece of run) process.stdout.write(piece.data);
  const { exit_code, duration_ms } = await run.result;

  if (exit_code === 0) {
    const built = await box.fs.stat({ path: `${folder}/${result}` });
    console.log(`built ${result}: ${built.size} bytes in ${duration_ms} ms`);
    const link = await client.fs_share({ machine: computer, path: built.path, expires: "1h" });
    console.log(`download within an hour, signed in to CMDOP: ${link.url}`);
  } else {
    console.log(`the build failed; its folder stays: ${folder}`);
    process.exitCode = 1;
  }
} finally {
  await client.close();
}
