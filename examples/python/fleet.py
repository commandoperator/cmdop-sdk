"""Inspect online computers, with each one's connection quality when it reports one."""
import cmdop

failed = False
inspected = 0
with cmdop.connect() as client:
    machines = client.machines_list(deadline=15)
    print(f"{len(machines)} machines")
    for machine in machines:
        label = f"{machine.name} ({machine.id})"
        if machine.state != "online":
            print(f"  {label}: {machine.state}")
            continue
        # cmdop 0.1.32 and later measure their connection; older programs leave `link` out.
        link = machine.link
        quality = f"; link {link.grade}, {link.rtt_ms} ms, {link.loss_pct}% loss" if link else ""
        if "sys_info" not in machine.tools:
            print(f"  {label}: sys_info unavailable{quality}")
            continue
        try:
            info = client.machine(machine.id).sys.info(deadline=15)
        except (cmdop.CmdopError, cmdop.CarrierError) as error:
            if isinstance(error, cmdop.CmdopError) and error.code == "denied":
                # A normal member of a fleet: its owner lets nothing be read there.
                print(f"  {label}: its settings do not allow reading{quality}")
                continue
            reason = error.code if isinstance(error, cmdop.CmdopError) else "connection error"
            print(f"  {label}: {reason}")
            failed = True
            continue
        inspected += 1
        print(f"  {label}: {info.os} {info.arch}, {info.cpus} CPUs, "
              f"{info.memory_available / 2**30:.1f} of {info.memory_total / 2**30:.1f} GiB available{quality}")
if failed or inspected == 0:
    raise SystemExit(1)
