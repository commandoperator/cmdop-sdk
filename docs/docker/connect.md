# Connect a Docker container

The [CMDOP Docker repository](https://github.com/commandoperator/cmdop-docker)
includes the sample product, its local MCP server, the Python SDK and the CMDOP machine client.
With Docker Compose running, take it and connect the container:

```sh
git clone https://github.com/commandoperator/cmdop-docker.git
cd cmdop-docker/reference
./connect --name my-product-demo
```

The command builds the image with the latest stable CMDOP client and prompts for
your existing account email and sign-in code. It waits for the registered machine
to connect, then prints the SDK machine ID and the workspace URL when available.
Look for `my-product-demo` under **Computers**. Compose keeps the machine
identity in a named volume. On subsequent
starts, run `./connect` from the same project to rebuild and reconnect using the
saved link and machine name. If the server refuses a machine you want to enroll
again, run `docker compose stop report-app && ./connect --sign-in`. The home
volume retains its identity. If the workspace has reached its machine limit,
review the limit in the dashboard.

This sample is distributed as source, for Linux on amd64 and arm64: you build it yourself. For a container without the sample,
start [the ready image](../docker.md#start-a-container).

[Read the report from the connected container](call.md).
