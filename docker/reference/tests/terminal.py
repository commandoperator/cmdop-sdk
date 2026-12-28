"""The sign-in at a terminal, without a network and without an account: terminal.py <image>"""
import os
import pty
import select
import subprocess
import sys
import time

IMAGE = sys.argv[1]
NAME = f"cmdop-terminal-test-{os.getpid()}"
EMAIL = "a new address makes one): "


def docker(*args: str) -> str:
    done = subprocess.run(["docker", *args], capture_output=True, text=True)
    return done.stdout + done.stderr


def main() -> None:
    pid, terminal = pty.fork()
    if pid == 0:
        os.execvp("docker", ["docker", "run", "-it", "--name", NAME, "--network", "none", IMAGE])
    seen = ""

    def until(words: str) -> None:
        nonlocal seen
        end = time.time() + 40
        while words not in seen:
            if time.time() > end:
                raise SystemExit(f"never said: {words}\n---\n{seen}")
            if select.select([terminal], [], [], 1)[0]:
                try:
                    seen += os.read(terminal, 4096).decode(errors="replace")
                except OSError:
                    raise SystemExit(f"ended before: {words}\n---\n{seen}") from None
        seen = seen.split(words, 1)[1]

    until("Ctrl-C asks for it again")
    until(EMAIL)
    modes = docker("exec", NAME, "sh", "-c", "stty -a < /proc/1/fd/0")
    if " iutf8" not in modes or "-iutf8" in modes:
        raise SystemExit("Backspace takes half of a letter that is not Latin: " + modes)
    os.write(terminal, b"\x03")  # at the question for the email
    until("Enter: try again")
    os.write(terminal, b"\n")
    until(EMAIL)
    os.write(terminal, b"nobody@example.invalid\n")  # no network: the sign-in fails
    until("Enter: try again")
    os.write(terminal, b"\n")
    until(EMAIL)
    os.write(terminal, b"\x03")
    until("Enter: try again")
    os.write(terminal, b"\x03")  # and out
    until("To begin again")
    time.sleep(2)
    state = docker("inspect", "--format", "{{.State.Status}} {{.State.ExitCode}}", NAME).strip()
    if state != "exited 0":
        raise SystemExit("the container did not end: " + state)
    print("the sign-in at a terminal: ok")


try:
    main()
finally:
    docker("rm", "-f", NAME)
