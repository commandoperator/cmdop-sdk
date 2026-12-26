import { connect } from "@cmdop/sdk";

const client = connect();
try {
  for (const machine of await client.machines()) {
    const info = await client.machine(machine.id).info();
    console.log(info.name, info.state, info.os, info.arch);
  }
} finally {
  await client.close();
}
