# Docker

**In short:** `ghcr.io/commandoperator/cmdop` makes a container one more computer in your account: one command, no open port.

## Start a container

```sh
docker run -it --name cmdop --hostname my-container --restart unless-stopped \
  -e CMDOP_RESTARTED_BY_CONTAINER=1 -v cmdop-home:/home/cmdop ghcr.io/commandoperator/cmdop
```

It asks for your email and the code from the letter; a new address makes an account. A mistake in the email? Ctrl-C asks for it
again. Then it runs. Ctrl-P and Ctrl-Q give your terminal back and leave it running.

"The container name is already in use" means that an earlier start is still there: `docker rm -f cmdop`, then the same command. What
is signed in stays signed in.

`my-container` now shows under **Computers** on your page. The volume `cmdop-home` holds its key and its sign-in: keep it
private, and give every container its own.

The image is for Linux on amd64 and arm64: Debian with the CMDOP client, git, curl, Python, jq, ripgrep, an SSH client and more.
It runs as a user without root rights. `ghcr.io/commandoperator/cmdop:slim` is the client alone. Both follow the stable
client within a day. How they are built stands [on GitHub](https://github.com/commandoperator/cmdop-docker/tree/main/reference/machine).

## Without a terminal

Started in the background, with `docker run -d` or Compose, the container waits for its sign-in. Give it with:

```sh
docker exec -it cmdop cmdop setup
```

A [Compose file](https://github.com/commandoperator/cmdop-docker/tree/main/reference/machine#without-a-terminal-compose-a-server) stands
in the repository, and how to add more tools.

## Put it into the image of your application

The client is one file. Copy it in, and agents work beside your program:

```dockerfile
FROM python:3.13-slim
COPY --from=ghcr.io/commandoperator/cmdop /opt/cmdop/bin/cmdop /usr/local/bin/cmdop
```

The image needs root certificates (`ca-certificates`). Run `cmdop setup` once with a volume for the home folder of its user,
then `cmdop run`.

## Try the report application

A sample with a local MCP server. To run it whole, [connect the Docker demo](docker/connect.md). To test the report tool alone, without an account:

With Docker running, build the application from the
[sample's source](https://github.com/commandoperator/cmdop-docker/tree/main/reference/report-fixture):

```sh
docker build -t cmdop-report-fixture:local 'https://github.com/commandoperator/cmdop-docker.git#main:reference/report-fixture'
docker run --rm --network none --cap-drop ALL cmdop-report-fixture:local python /opt/report/read_report.py
```

The client opens a stdio session, discovers the application's `latest_build` tool
and calls it. The expected output is the report packaged with the example:

```json
{"job": "demo-build", "tests_passed": 3, "tests_failed": 0}
```

To call the same tool from an MCP client on the host, configure its stdio server
command as `docker` with these arguments:

```json
["run", "--rm", "-i", "--network", "none", "--cap-drop", "ALL", "cmdop-report-fixture:local"]
```

Keep stdin open with `-i` and leave TTY allocation off so the client can exchange
protocol messages with the server. This example runs locally without a CMDOP account.

## Read the report with the Python SDK

[Read the report using a scoped token](docker/call.md) and the registered container’s machine ID.

## Read the container's report from your agent

[Try the connected-chat prompt](docker/call.md#read-the-containers-report-from-your-agent) to call the container’s local MCP tool and see the request in Activity.

## Update or recover the container

[Rebuild or restore the client](docker/updates.md) and keep the existing registration.
