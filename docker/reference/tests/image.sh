#!/bin/sh
# The image of the CMDOP client, before it is published: image.sh <image> <version> <amd64|arm64> <latest|slim>
set -eu
image=$1 version=$2 arch=$3 kind=$4
offline() { docker run --rm --network none --cap-drop ALL --security-opt no-new-privileges "$@"; }

test "$(docker image inspect --format '{{.Architecture}}' "$image")" = "$arch"
offline "$image" --version | grep -F "cmdop $version "
offline "$image" licenses | grep -ci license

# The program is the one that the signed release list names.
expected=$(python3 "$(dirname "$0")/release.py" sha256 "$arch")
actual=$(offline --entrypoint sha256sum "$image" /opt/cmdop/bin/cmdop)
test "${actual%% *}" = "$expected"

# Nobody's identity is in the image, and nothing of the build.
offline --entrypoint sh "$image" -ec '
  test "$(id -u)" = 10001
  test ! -e "$HOME/.config" && test ! -e "$HOME/.local"
  test ! -e /tmp/install-cmdop.sh
  # An update replaces the program in its own folder.
  cp /opt/cmdop/bin/cmdop /opt/cmdop/bin/cmdop.new && mv /opt/cmdop/bin/cmdop.new /opt/cmdop/bin/cmdop && cmdop --version > /dev/null'

# The identity is made on first use, differs between two volumes and stays with its volume.
a=cmdop-image-test-a-$$ b=cmdop-image-test-b-$$
trap 'docker volume rm -f "$a" "$b" > /dev/null' EXIT
key() { offline -v "$1:/home/cmdop" "$image" key; }
first=$(key "$a") again=$(key "$a") other=$(key "$b")
test -n "$first" && test "$first" = "$again" && test "$first" != "$other"

# The tools of `latest`; `slim` has none of them.
if [ "$kind" = latest ]; then
  offline --entrypoint sh "$image" -ec 'for t in curl file git jq less ssh ps python3 pip3 rg rsync unzip wget xz zip; do command -v $t > /dev/null || { echo "$t is missing"; exit 1; }; done
    python3 -m venv /tmp/v && /tmp/v/bin/python -c "import ssl"'
else
  offline --entrypoint sh "$image" -ec '! command -v git && ! command -v python3 && ! command -v curl'
fi

# Without a sign-in and without a terminal it waits and says how to sign in; `docker stop` ends it at once.
box=cmdop-image-test-$$
trap 'docker rm -f "$box" > /dev/null 2>&1 || true; docker volume rm -f "$a" "$b" > /dev/null' EXIT
until_logged() { n=0; until docker logs "$box" 2>&1 | grep -qF "$1"; do n=$((n+1)); [ $n -lt 30 ] || { docker logs "$box"; echo "never said: $1" >&2; exit 1; }; sleep 1; done; }
docker run -d --name "$box" --network none --cap-drop ALL -v "$a:/home/cmdop" "$image" > /dev/null
until_logged 'docker exec -it <this container> cmdop setup'
# The sign-in arrives (a server of one's own that does not exist; nobody is contacted): the client starts by itself, right
# under tini, which is what lets it update itself.
docker exec "$box" cmdop setup --unattended --server wss://cmdop.example.invalid/ws/machine > /dev/null
until_logged 'Signed in. CMDOP starts.'
sleep 2
docker exec "$box" sh -ec '
  test "$(readlink /proc/1/exe)" = /usr/bin/tini
  for p in /proc/[0-9]*; do
    case "$(readlink $p/exe 2>/dev/null)" in */cmdop) set -- $(cat $p/stat); test "$4" = 1 && exit 0 ;; esac
  done
  echo "the client does not run under tini" >&2; exit 1'
# The same volume in a new container: signed in, no question.
docker rm -f "$box" > /dev/null
docker run -d --name "$box" --network none --cap-drop ALL -v "$a:/home/cmdop" "$image" > /dev/null
sleep 3
test "$(docker inspect --format '{{.State.Running}}' "$box")" = true
if docker logs "$box" 2>&1 | grep -F 'waits for a sign-in'; then exit 1; fi
began=$(date +%s); docker stop -t 20 "$box" > /dev/null; test $(($(date +%s) - began)) -lt 15

# With a terminal a mistake is put right on the spot.
python3 "$(dirname "$0")/terminal.py" "$image"

# The certificates work: the client asks our server for the newest version.
docker run --rm "$image" update --check
echo "image $version $arch $kind: ok"
