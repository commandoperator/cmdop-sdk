"""The OS and CPU of the first online machine; it fails when no machine answers."""
import cmdop

with cmdop.connect() as client:
    online = next((machine for machine in client.machines() if machine["online"]), None)
    if online is None:
        raise RuntimeError("Bring a machine online on your CMDOP page.")
    info = client.machine(online["id"]).sys.info()
    if not info.os or info.cpus < 1:
        raise RuntimeError("sys_info gave no OS or CPU count")
    print(info.os, info.arch, info.cpus)
