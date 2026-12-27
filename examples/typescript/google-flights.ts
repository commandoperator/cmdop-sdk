// Find nonstop flights from Bali to Bangkok with a tool that runs on your computer.
//
//   npx tsx google-flights.ts <computer> <YYYY-MM-DD> [path of uvx on that computer]

import { readFile } from "node:fs/promises";
import { connect } from "@cmdop/sdk";

// What the helper prints, as far as this program reads it.
type Flight = { flight: string; departure: string; arrival_airport: string; price: number; currency: string };

const [computer, date, uvx = "uvx", ...extra] = process.argv.slice(2);
if (!computer || !date || extra.length > 0) {
  console.error("usage: npx tsx google-flights.ts <computer> <YYYY-MM-DD> [path of uvx on that computer]");
  process.exit(1);
}

// The helper goes in as standard input: nothing is written to that computer but uv's own cache.
const helper = await readFile(new URL("../shared/search_flights.py", import.meta.url), "utf8");

const client = connect();
try {
  const result = await client.machine(computer).exec_run({
    argv: [uvx, "--from", "flights[mcp]==0.11.1", "python", "-", date],
    stdin: helper,
    timeout_secs: 120,
  });

  if (result.exit_code === 0) {
    const { flights }: { flights: Flight[] } = JSON.parse(result.stdout);
    for (const { flight, departure, arrival_airport, price, currency } of flights) {
      console.log(`${flight}  ${departure.slice(11, 16)}  to ${arrival_airport}  ${price.toFixed(0)} ${currency}`);
    }
    console.log(`${flights.length} cheapest nonstop flights on ${date}`);
  } else {
    console.error(result.stderr);
    console.log("the search did not work on that computer");
    process.exitCode = 1;
  }
} finally {
  await client.close();
}
