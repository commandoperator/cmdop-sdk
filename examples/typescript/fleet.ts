// Inspect online computers, with each one's connection quality when it reports one.
import { CarrierError, CmdopError, connect } from "@cmdop/sdk";

const client = connect();
let inspected = 0;
try {
  const machines = await client.machines_list({}, { deadline: 15_000 });
  console.log(`${machines.length} machines`);
  for (const machine of machines) {
    const label = `${machine.name} (${machine.id})`;
    if (machine.state !== "online") {
      console.log(`  ${label}: ${machine.state}`);
      continue;
    }
    // cmdop 0.1.32 and later measure their connection; older programs leave `link` out.
    const link = machine.link;
    const quality = link ? `; link ${link.grade}, ${link.rtt_ms} ms, ${link.loss_pct}% loss` : "";
    if (!machine.tools.includes("sys_info")) {
      console.log(`  ${label}: sys_info unavailable${quality}`);
      continue;
    }
    try {
      const info = await client.machine(machine.id).sys.info({}, { deadline: 15_000 });
      const gib = (bytes: number) => (bytes / 2 ** 30).toFixed(1);
      inspected += 1;
      console.log(`  ${label}: ${info.os} ${info.arch}, ${info.cpus} CPUs, ${gib(info.memory_available)} of ${gib(info.memory_total)} GiB available${quality}`);
    } catch (error) {
      if (!(error instanceof CmdopError || error instanceof CarrierError)) throw error;
      if (error instanceof CmdopError && error.code === "denied") {
        // A normal member of a fleet: its owner lets nothing be read there.
        console.log(`  ${label}: its settings do not allow reading${quality}`);
        continue;
      }
      console.log(`  ${label}: ${error instanceof CmdopError ? error.code : "connection error"}`);
      process.exitCode = 1;
    }
  }
  if (inspected === 0) process.exitCode = 1;
} finally {
  await client.close();
}
