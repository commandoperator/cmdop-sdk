# Client updates in Docker

**In short:** Rebuild the reference image to pick up the latest stable CMDOP release and recreate the container with its existing machine-home volume.

## Upgrade a container from the ready image

```sh
docker pull ghcr.io/commandoperator/cmdop && docker rm -f cmdop
```

Then [start it again](../docker.md#start-a-container) with the same volume: the same computer comes online without
another sign-in.

## Upgrade the reference application

From the checkout you enrolled from, open the same Compose directory and rebuild the application:

```sh
cd cmdop-docker/reference
docker compose up -d --build report-app
docker compose exec -T report-app cmdop --version
docker compose exec -T report-app python /opt/report/wait_online.py
```

The installer verifies the release binary during the build. The home volume holds
the identity and registration. Use the registered machine ID to confirm that your
application can still [read the report](call.md) after the container reconnects:
the same machine comes online without another sign-in.

## Updates while the container is running

The client in the container updates itself: it replaces its own file, ends, and Docker starts the container again
with the new version. The reference application is set up for that. In an image of your own it takes four things:

- `CMDOP_RESTARTED_BY_CONTAINER=1` in the environment: your word that the container is started again.
- `restart: unless-stopped`, or another policy that does start it again.
- `cmdop run` as process 1, or directly under `tini` or Docker's own init (`init: true`). Not behind a shell or another init:
  the client then does not update itself.
- The folder of the program writable for the user it runs as. Keep your application and the system folders read-only
  to that user.

An update lives in the container, not in the image: a new container starts with the version that the image was built
with. Rebuild the image from time to time.

## Recover a client that exits at startup

If a runtime update leaves the client unable to start, the existing container
records the exact image it started from. From the reference directory, recover
that baseline even if a later build moved the local image tag. Keep the failed
container until you have retrieved its image ID.

```sh
container_id=$(docker compose ps -a -q report-app)
image_id=$(docker inspect --format '{{.Image}}' "$container_id")
docker run --pull never --rm --network none "$image_id" --version
printf 'services:\n  report-app:\n    image: %s\n' "$image_id" |
  docker compose -f compose.yaml -f - up -d --pull never --no-build --force-recreate --no-deps report-app
docker compose exec -T report-app python /opt/report/wait_online.py
```

Recreation restores the executable from the image and reattaches the existing
machine-home volume. Files kept only in the container's writable layer are
discarded. Confirm the same machine ID is online in your workspace.

[Docker overview](../docker.md) · [Enroll a container](connect.md)
