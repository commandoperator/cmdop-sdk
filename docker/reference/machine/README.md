# The CMDOP image

`ghcr.io/commandoperator/cmdop`: a container as one more computer in your CMDOP account. Your AI agents and your code
run commands and move files in it, under the access you give them. It connects out, so it needs no open port.

Linux, amd64 and arm64. Debian with the CMDOP client and the tools an agent reaches for first: git, curl, Python with pip and
venv, jq, ripgrep, an SSH client, rsync, zip. It runs as the user `cmdop` (10001), not as root.

## Start

```sh
docker run -it --name cmdop --hostname my-container --restart unless-stopped \
  -e CMDOP_RESTARTED_BY_CONTAINER=1 -v cmdop-home:/home/cmdop ghcr.io/commandoperator/cmdop
```

It asks for your email and the code from the letter; a new address makes an account. A mistake in the email? Ctrl-C asks for it
again. Then it runs. Ctrl-P and Ctrl-Q give your
terminal back and leave it running.

"The container name is already in use": an earlier start is still there. `docker rm -f cmdop`, then the same command. What is
signed in stays signed in.

`my-container` now shows under **Computers** on your page. Ask your agent, for example: *On my-container, clone this repository
and run its tests.*

The volume `cmdop-home` holds the key of this computer and its sign-in. Keep it private, and give every container its own.
Setup may say "Service not started": in a container Docker is the service.

## Without a terminal: Compose, a server

Started in the background the container waits for its sign-in:

```yaml
services:
  cmdop:
    image: ghcr.io/commandoperator/cmdop
    hostname: my-container
    restart: unless-stopped
    environment:
      CMDOP_RESTARTED_BY_CONTAINER: "1"
    volumes:
      - cmdop-home:/home/cmdop
volumes:
  cmdop-home:
```

```sh
docker compose up -d
docker compose exec cmdop cmdop setup
```

## More tools

Install what your work needs in an image of your own:

```dockerfile
FROM ghcr.io/commandoperator/cmdop
USER root
RUN apt-get update && apt-get install -y --no-install-recommends nodejs npm
USER cmdop
```

`ghcr.io/commandoperator/cmdop:slim` is the client alone, without the tools.

## Put it into the image of your application

The client is one file. Copy it in, and agents work beside your program:

```dockerfile
FROM python:3.13-slim
COPY --from=ghcr.io/commandoperator/cmdop /opt/cmdop/bin/cmdop /usr/local/bin/cmdop
```

The image needs root certificates (`ca-certificates`), which `python`, `node` in their full size and most others have. Run
`cmdop setup` once with a volume for the home folder of its user, then `cmdop run`.

## Updates

With `CMDOP_RESTARTED_BY_CONTAINER=1` and a restart policy the client updates itself, and Docker starts the new version. A new
container starts with the version of its image, so pull now and then:

```sh
docker pull ghcr.io/commandoperator/cmdop && docker rm -f cmdop
```

Then start it as above. The volume keeps the computer the same one, without another sign-in.

`latest` and `slim` follow the stable client within a day. A version has its own names, `<version>` and `<version>-slim`.

## Stop and remove

`docker stop cmdop` takes it offline. To take it out of your account:

```sh
docker rm -f cmdop
docker run --rm -it -v cmdop-home:/home/cmdop ghcr.io/commandoperator/cmdop signout
docker volume rm cmdop-home
```

## Build it yourself

The image is built from the [Dockerfile](Dockerfile) here, on GitHub's own amd64 and arm64 machines. Its
[workflow](https://github.com/commandoperator/cmdop-docker/blob/main/.github/workflows/image.yml) verifies the [signature](../tests/release.py) of the release list, compares
the client with the SHA-256 in it and [tests](../tests/image.sh) the image before it is published.

```sh
docker build -t cmdop reference/machine
```
