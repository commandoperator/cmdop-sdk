// Put one file on several computers, each in ~/cmdop-examples.
//
//   npx tsx send-file.ts <file> <computer> [<computer> ...]

import { basename } from "node:path";
import { CarrierError, CmdopError, connect, UploadError, uploadFile } from "@cmdop/sdk";

const [source, ...computers] = process.argv.slice(2);
if (!source || computers.length === 0) {
  console.error("usage: npx tsx send-file.ts <file> <computer> [<computer> ...]");
  process.exit(1);
}

const client = connect();
try {
  for (const computer of computers) {
    const box = client.machine(computer);
    try {
      const { home } = await box.sys.info({});
      // The file is only created: when one is there already, it stays and the upload is refused.
      const sent = await uploadFile(box, source, `${home}/cmdop-examples/${basename(source)}`, { mkdirs: true });
      console.log(`${computer}: ${sent.path}, ${sent.size} bytes, checksum verified`);
    } catch (error) {
      const known = error instanceof CmdopError || error instanceof CarrierError || error instanceof UploadError;
      if (!known) throw error;
      console.log(`${computer}: not sent`);
      console.error(`  ${error.cause ?? error}`);
      process.exitCode = 1;
    }
  }
} finally {
  await client.close();
}
