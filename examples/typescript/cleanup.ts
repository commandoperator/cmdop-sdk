// Free disk space: look first, ask the person at that computer, then clean.
//
//   npx tsx cleanup.ts <computer>              only looks
//   npx tsx cleanup.ts <computer> --apply      asks on that computer's screen, then removes old caches

import { connect, type Machine } from "@cmdop/sdk";

const args = process.argv.slice(2);
const apply = args.includes("--apply");
const [computer, ...extra] = args.filter((arg) => arg !== "--apply");
if (!computer || extra.length > 0) {
  console.error("usage: npx tsx cleanup.ts <computer> [--apply]");
  process.exit(1);
}

// Caches that npm, pnpm and Cargo download again when they need them. Nothing else is ever touched.
const OLD_CACHES = { targets: ["cache:npm", "cache:pnpm", "cache:cargo"], older_than_days: 30 };

const mb = (bytes: number) => `${Math.floor(bytes / 1_000_000)} MB`;

// You gave the permission with --apply and the token's access. The person can only stop it.
async function personAgrees(box: Machine, bytes: number) {
  const reply = await box.person.ask({
    question: `Remove ${mb(bytes)} of old caches?`,
    options: [
      { id: "clean", label: "Remove them" },
      { id: "keep", label: "Keep them" },
    ],
  });
  return reply.outcome === "answered" && reply.answer === "clean";
}

const client = connect();
try {
  const box = client.machine(computer);
  const usage = await box.disk.usage(OLD_CACHES);
  for (const { label, cleanable_bytes, bytes } of usage.targets) {
    console.log(`${label}: ${mb(cleanable_bytes)} of ${mb(bytes)} not used for 30 days`);
  }

  if (!apply) {
    console.log("nothing removed; add --apply to ask and clean");
  } else if (!(await personAgrees(box, usage.cleanable_bytes))) {
    console.log("nothing removed; nobody agreed on that computer");
  } else {
    const done = await box.disk.clean({ ...OLD_CACHES, dry_run: false });
    for (const { target, left } of done.targets) {
      if (left) console.log(`${target}: left, ${left}`);
    }
    console.log(`removed: ${mb(done.freed_bytes)}`);
  }
} finally {
  await client.close();
}
