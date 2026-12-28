# CMDOP in a container

A container can be one of your computers: agents and programs then run commands and read files in it.

```sh
docker run -it --name cmdop --hostname my-container --restart unless-stopped \
  -e CMDOP_RESTARTED_BY_CONTAINER=1 -v cmdop-home:/home/cmdop \
  ghcr.io/commandoperator/cmdop
```

It asks for your email and a code, and then the container is online. The volume `cmdop-home` keeps the sign-in.

The image, its variants and an application with CMDOP beside it, with Compose, are in
[cmdop-docker](https://github.com/commandoperator/cmdop-docker). To call the container from your own program, read
[the guide for callers](../docs/docker/call.md).

[Overview](../docs/docker.md) · [Connecting](../docs/docker/connect.md) · [Updates](../docs/docker/updates.md)
