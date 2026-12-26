import cmdop

with cmdop.connect() as client:
    for machine in client.machines():
        info = client.machine(machine["id"]).info()
        print(info.name, info.state, info.os, info.arch)
