"""Writes fixtures/<id>.json: what the stand-in answers to each example, and what must be called.

One place for the three computers of every story: `studio` (a Mac), `box` (Linux) and `attic` (offline).
"""

import base64
import json
import struct
import zlib
from pathlib import Path

HERE = Path(__file__).parent
TOOLS = ["sys_info", "exec_run", "fs_search", "screen_capture", "person_ask"]


def row(name, os, arch, state="online"):
    return {"id": f"id-{name}", "name": name, "own_name": name, "os": os, "arch": arch, "program": "0.1.73", "dirty": False, "tools": TOOLS if state == "online" else [],
            "online": state == "online", "state": state, "epoch": 1, "since": 1798300000, "last_seen": 1798360000}


MACHINES = [row("studio", "macos", "aarch64"), row("box", "linux", "x86_64"), row("attic", "linux", "aarch64", "offline")]
LIST = {"tool": "machines_list", "ok": MACHINES}


def sys_info(name, by_id=True, **more):
    mac = name == "studio"
    info = {"hostname": name, "os": "macos" if mac else "linux", "os_version": "macOS 27.3" if mac else "Debian 13", "arch": "aarch64" if mac else "x86_64", "cpus": 18 if mac else 8,
            "memory_total": 48 << 30 if mac else 32 << 30, "memory_available": 21 << 30 if mac else 26 << 30, "uptime": 90_000, "home": "/Volumes/Data/ann" if mac else "/home/ann",
            "disks": [{"mount": "/", "total": 994_000_000_000 if mac else 512_000_000_000, "available": 412_000_000_000 if mac else 97_000_000_000}]}
    return {"tool": "sys_info", "machine": f"id-{name}" if by_id else name, "ok": {**info, **more}}


def ran(stdout="", stderr="", code=0, ms=12):
    return {"stdout": stdout, "stderr": stderr, "exit_code": code, "duration_ms": ms, "timed_out": False, "cancelled": False, "truncated": False}


def info(name, os, arch, state):
    return {"tool": "machine_info", "args": {"machine": f"id-{name}"}, "ok": {"id": f"id-{name}", "name": name, "own_name": name, "os": os, "arch": arch, "state": state, "program": "0.1.73",
            "last_seen": 1798360000, "missing": {"ip": "needs_exec", "system": "denied" if state == "online" else "offline"}}}


def shared(machine, path, name, size=2048):
    return {"tool": "fs_share", "args": {"machine": machine, "path": path, "expires": "1h"},
            "ok": {"url": f"https://ann.cmdop.dev/share/{name}", "name": name, "size": size, "type": "text/html", "expires_at": 1798363600}}


def png(width=8, height=5):
    part = lambda kind, data: struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    rows = b"".join(b"\0" + b"\x33\x66\x99" * width for _ in range(height))
    return base64.b64encode(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)) + part(b"IDAT", zlib.compress(rows)) + part(b"IEND", b"")).decode()


def shot(name):
    return {"tool": "screen_capture", "machine": f"id-{name}",
            "ok": {"audit_id": "a1", "geometry": {"display": 1, "image_w": 8, "image_h": 5, "origin_x": 0, "origin_y": 0, "scale": 1.0}, "image": {"data": png(), "format": "png", "width": 8, "height": 5}}}


def fails(tool, machine, code, message="no", **more):
    return {"tool": tool, "machine": machine, "error": {"code": code, "message": message}, **more}


def upload(machine, path, **more):
    return {"tool": "fs_upload", "machine": machine, "path": path, **more}


ASK = {"question": "Which report would you like?", "options": [{"id": "week", "label": "This week"}, {"id": "month", "label": "This month"}]}
CACHES = {"targets": ["cache:npm", "cache:pnpm", "cache:cargo"], "older_than_days": 30}
CLEAN = {"question": "Remove 1210 MB of old caches?", "options": [{"id": "clean", "label": "Remove them"}, {"id": "keep", "label": "Keep them"}]}


def target(kind, label, size, old):
    return {"target": f"cache:{kind}", "label": label, "bytes": size, "cleanable_bytes": old, "items": []}


USAGE = {"tool": "disk_usage", "machine": "studio", "args": CACHES, "ok": {"bytes": 3_000_000_000, "cleanable_bytes": 1_210_000_000, "truncated": False,
         "targets": [target("npm", "npm", 1_900_000_000, 812_000_000), target("cargo", "Cargo", 1_100_000_000, 398_000_000)]}}
AGENT = {"id": "claude-code", "name": "Claude Code", "protocol": "headless_json", "installed": True, "tier": "text_only", "resume": True, "busy": False, "sign_in": "ok"}
PROMPT = {"agent": "claude-code", "prompt": "What is a race condition, in one sentence?", "tier": "text_only", "wait_secs": 240}
FLIGHTS = {"argv": ["uvx", "--from", "flights[mcp]==0.11.1", "python", "-", "2027-02-15"], "stdin": {"$has": ["async def main", "search_flights"]}, "timeout_secs": 120}
BUILD = r"/Volumes/Data/ann/cmdop-examples/build-\d+"


def flight(number, airline, hour, airport, price):
    return {"flight": number, "airline": airline, "departure": f"2027-02-15T{hour}:00", "arrival_airport": airport, "price": price, "currency": "USD", "booking_url": None}


def task(text, running, code=None):
    return {"ok": {"task": 41, "text": text, "running": running, "exit_code": code}}


def entry(call, at, machine, tool, outcome="ok", refused=False):
    return {"id": call, "machine": f"id-{machine}", "machine_name": machine, "tool": tool, "author": "agent:claude-code", "token": 3, "started": at, "ms": 40, "outcome": outcome, "refused": refused, "sealed": False}


def search(machine, *found, truncated=False):
    return {"tool": "fs_search", "machine": f"id-{machine}", "args": {"root": "Documents", "name": "*.pdf", "max_depth": 6, "limit": 50},
            "ok": {"root": "/x", "scanned": 90, "truncated": truncated, "matches": [{"path": path, "kind": "file", "size": size} for path, size in found]}}


VERSION = {"argv": ["git", "--version"], "timeout_secs": 60}
STORIES = {
    "hello": [{"calls": [info("studio", "macos", "aarch64", "online"), info("box", "linux", "x86_64", "online"), info("attic", "linux", "aarch64", "offline")]}],
    "command": [
        {"args": ["box", "make", "test"], "calls": [{"tool": "exec_run", "machine": "box", "args": {"command": "make test"},
         "chunks": [{"stream": "stdout", "data": "compiling\n"}, {"stream": "stderr", "data": "a warning\n"}, {"stream": "stdout", "data": "24 tests passed\n"}], "ok": ran("compiling\n24 tests passed\n", "a warning\n", ms=5310)}]},
        {"name": "fails", "args": ["box", "false"], "exit": 1, "calls": [{"tool": "exec_run", "machine": "box", "args": {"command": "false"}, "ok": ran(code=1, ms=3)}]},
        {"name": "signal", "args": ["box", "sleep 9"], "exit": 1, "calls": [{"tool": "exec_run", "machine": "box", "args": {"command": "sleep 9"}, "ok": {**ran(code=None, ms=70), "signal": 15}}]},
        {"name": "denied", "args": ["box"], "exit": 1, "calls": [fails("exec_run", "box", "denied", args={"command": "uname -a"})]},
    ],
    "ask-person": [
        {"args": ["studio"], "calls": [{"tool": "person_ask", "machine": "studio", "args": ASK, "ok": {"outcome": "answered", "answer": "week", "label": "This week"}}]},
        {"name": "closed", "args": ["studio"], "calls": [{"tool": "person_ask", "machine": "studio", "args": ASK, "ok": {"outcome": "closed"}}]},
        {"name": "timeout", "args": ["studio"], "calls": [{"tool": "person_ask", "machine": "studio", "args": ASK, "ok": {"outcome": "timeout"}}]},
    ],
    "send-file": [
        {"args": ["{data}/hello.txt", "studio", "box"], "calls": [sys_info("studio", False), upload("studio", "/Volumes/Data/ann/cmdop-examples/hello.txt"), sys_info("box", False), upload("box", "/home/ann/cmdop-examples/hello.txt")]},
        {"name": "one-is-offline", "args": ["{data}/hello.txt", "attic", "box"], "exit": 1, "calls": [fails("sys_info", "attic", "offline"), sys_info("box", False), upload("box", "/home/ann/cmdop-examples/hello.txt")]},
        {"name": "already-there", "args": ["{data}/hello.txt", "box"], "exit": 1, "calls": [sys_info("box", False), upload("box", "/home/ann/cmdop-examples/hello.txt", error={"code": "denied", "message": "the file is already there"})]},
    ],
    "files": [
        {"args": ["*.pdf", "Documents"], "calls": [LIST, search("studio", ("/Volumes/Data/ann/Documents/lease.pdf", 84211), ("/Volumes/Data/ann/Documents/2026/tax.pdf", 190334)), search("box", ("/home/ann/Documents/lease-signed.pdf", 91877), truncated=True)]},
        {"name": "no-folder", "args": ["*.pdf", "Documents"], "calls": [LIST, search("studio"), fails("fs_search", "id-box", "not_found", args={"$any": 1})]},
    ],
    "long-command": [
        {"args": ["start", "box", "make", "release"], "calls": [sys_info("box", False), {"tool": "task_start", "machine": "box", "args": {"command": "make release", "cwd": "/home/ann"}, "ok": {"task": 41, "pid": 900}}]},
        {"name": "follow", "args": ["follow", "box", "41"], "calls": [{"tool": "task_output", "machine": "box", "args": {"task": 41, "lines": 20},
         "replies": [task("compiling\n", True), task("compiling\nlinking\n", True), task("compiling\nlinking\nwrote app 2.1 MB\n", False, 0)]}]},
        {"name": "failed", "args": ["follow", "box", "41"], "exit": 1, "calls": [{"tool": "task_output", "machine": "box", "args": {"task": 41, "lines": 20}, **task("no space left\n", False, 2)}]},
    ],
    "activity": [{"args": ["24"], "calls": [
        {"tool": "history_search", "args": {"since": {"$re": r"\d{10}"}, "kind": ["tasks", "calls"], "limit": 100}, "ok": {
            "calls": [entry(9, 1798353900, "box", "exec_run"), entry(8, 1798350300, "studio", "fs_read"), entry(7, 1798350000, "studio", "fs_delete", "denied", True)],
            "tasks": [{"id": 41, "machine": "id-box", "machine_name": "box", "author": "agent:codex", "argv": ["make", "release"], "state": "ended", "code": 0, "created": 1798351200, "sealed": False},
                      {"id": 42, "machine": "id-box", "machine_name": "box", "author": "agent:codex", "argv": ["npm", "run", "watch"], "state": "running", "created": 1798354800, "sealed": False}]}},
        {"tool": "tasks_list", "ok": {"tasks": [{"id": 42, "machine": "id-box", "machine_name": "box", "author": "agent:codex", "argv": ["npm", "run", "watch"], "state": "running", "created": 1798354800, "sealed": False}], "outside": []}}]}],
    "cleanup": [
        {"args": ["studio"], "calls": [USAGE]},
        {"name": "agreed", "args": ["studio", "--apply"], "calls": [USAGE, {"tool": "person_ask", "machine": "studio", "args": CLEAN, "ok": {"outcome": "answered", "answer": "clean", "label": "Remove them"}},
         {"tool": "disk_clean", "machine": "studio", "args": {**CACHES, "dry_run": False}, "ok": {"dry_run": False, "freed_bytes": 812_000_000, "truncated": False, "targets": [
             {"target": "cache:npm", "files": 900, "freed_bytes": 812_000_000, "skipped": 0}, {"target": "cache:cargo", "files": 0, "freed_bytes": 0, "skipped": 0, "left": "its program is running"}]}}]},
        {"name": "refused", "args": ["studio", "--apply"], "calls": [USAGE, {"tool": "person_ask", "machine": "studio", "args": CLEAN, "ok": {"outcome": "answered", "answer": "keep", "label": "Keep them"}}]},
        {"name": "nobody", "args": ["studio", "--apply"], "calls": [USAGE, {"tool": "person_ask", "machine": "studio", "args": CLEAN, "ok": {"outcome": "timeout"}}]},
    ],
    "fleet": [{"args": ["studio"], "calls": [LIST, sys_info("studio"), sys_info("box", os_version="Debian <13>"), sys_info("studio", False),
        {"tool": "fs_write", "machine": "studio", "args": {"path": {"$re": r"/Volumes/Data/ann/cmdop-examples/fleet-\d+\.html"}, "create_only": True, "mkdirs": True,
            "data": "<!doctype html><meta charset=utf-8><title>My computers</title>\n<h1>My computers</h1>\n<table>\n"
                    "<tr><td>studio</td><td>macOS 27.3</td><td>18 CPUs</td><td>21 GiB of 48 GiB memory free</td><td>412 GB of 994 GB disk free</td></tr>\n"
                    "<tr><td>box</td><td>Debian &lt;13&gt;</td><td>8 CPUs</td><td>26 GiB of 32 GiB memory free</td><td>97 GB of 512 GB disk free</td></tr>\n"
                    "<tr><td>attic</td><td>offline</td></tr>\n</table>\n"},
         "ok": {"created": True, "path": "$path", "sha256": "0" * 64, "size": 700}},
        shared("studio", {"$re": r"/Volumes/Data/ann/cmdop-examples/fleet-\d+\.html"}, "fleet.html")]}],
    "check-everywhere": [
        {"args": ["git", "--version"], "calls": [LIST, {"tool": "exec_run", "machine": "id-studio", "args": VERSION, "ok": ran("git version 2.52.0\n")}, {"tool": "exec_run", "machine": "id-box", "args": VERSION, "ok": ran("git version 2.47.3\n")}]},
        {"name": "one-fails", "args": ["git", "--version"], "exit": 1, "calls": [LIST, {"tool": "exec_run", "machine": "id-studio", "args": VERSION, "ok": ran("git version 2.52.0\n")}, {"tool": "exec_run", "machine": "id-box", "args": VERSION, "ok": ran("", "sh\ngit: not found\n", 127)}]},
        {"name": "one-refuses", "args": ["git", "--version"], "calls": [LIST, {"tool": "exec_run", "machine": "id-studio", "args": VERSION, "ok": ran("git version 2.52.0\n")}, fails("exec_run", "id-box", "denied", args=VERSION)]},
    ],
    "build-elsewhere": [
        {"args": ["studio", "{data}/hello.c", "cc -O2 -Wall -o hello hello.c", "hello"], "calls": [sys_info("studio", False), upload("studio", {"$re": BUILD + r"/hello\.c"}),
            {"tool": "exec_run", "machine": "studio", "args": {"command": "cc -O2 -Wall -o hello hello.c", "cwd": {"$re": BUILD}, "timeout_secs": 600}, "chunks": [{"stream": "stderr", "data": "hello.c: no warnings\n"}], "ok": ran("", "hello.c: no warnings\n", ms=420)},
            {"tool": "fs_stat", "machine": "studio", "args": {"path": {"$re": BUILD + "/hello"}}, "ok": {"path": "$path", "kind": "file", "size": 33432, "writable": True}},
            shared("studio", {"$re": BUILD + "/hello"}, "hello", 33432)]},
        {"name": "fails", "args": ["studio", "{data}/hello.c", "cc nothing.c", "hello"], "exit": 1, "calls": [sys_info("studio", False), upload("studio", {"$re": BUILD + r"/hello\.c"}),
            {"tool": "exec_run", "machine": "studio", "args": {"command": "cc nothing.c", "cwd": {"$re": BUILD}, "timeout_secs": 600}, "chunks": [{"stream": "stderr", "data": "no such file\n"}], "ok": ran("", "no such file\n", 1)}]},
    ],
    "screen-wall": [{"args": ["{work}/wall"], "calls": [LIST, shot("studio"), fails("screen_capture", "id-box", "unknown_tool")],
        "files": {"wall/1.png": {"base64": png()}, "wall/index.html": {"has": ["<img src=1.png><figcaption>studio</figcaption>", "<p>unknown_tool</p><figcaption>box</figcaption>", "<p>offline</p><figcaption>attic</figcaption>"]}}}],
    "agents": [
        {"args": ["studio"], "calls": [{"tool": "agent_list", "machine": "studio", "ok": {"default": "claude-code", "agents": [AGENT, {**AGENT, "id": "codex", "name": "Codex", "sign_in": "signed_out"}, {**AGENT, "id": "other", "name": "Other", "installed": False}]}}]},
        {"name": "asked", "args": ["studio", "claude-code", "What is a race condition, in one sentence?"], "calls": [{"tool": "agent_prompt", "machine": "studio", "args": PROMPT,
            "ok": {"agent": "claude-code", "state": "done", "task": 12, "tier": "text_only", "session": "s1", "text": "Two things happen at once and the result depends on which one is first."}}]},
        {"name": "still-running", "args": ["studio", "claude-code", "What is a race condition, in one sentence?"], "exit": 3, "calls": [{"tool": "agent_prompt", "machine": "studio", "args": PROMPT, "ok": {"agent": "claude-code", "state": "running", "task": 12, "tier": "text_only"}}]},
        {"name": "failed", "args": ["studio", "claude-code", "What is a race condition, in one sentence?"], "exit": 1, "calls": [{"tool": "agent_prompt", "machine": "studio", "args": PROMPT, "ok": {"agent": "claude-code", "state": "failed", "error": "it is not signed in", "reason": "signed_out", "task": 12, "tier": "text_only"}}]},
    ],
    "capability": [
        {"args": [], "calls": [{"tool": "capabilities_list", "ok": [{"name": "latest_backup", "machine": "box", "machine_id": "id-box", "description": "When the last backup ended, and its size", "risk": "read", "state": "ready"}]}]},
        {"name": "run", "args": ["latest_backup", "{\"disk\":\"photos\"}"], "calls": [{"tool": "capability_call", "args": {"name": "latest_backup", "args": {"disk": "photos"}, "wait_secs": {"$any": 1}}, "ok": {"ended": "2026-12-26T22:10:00Z", "gigabytes": 412}}]},
        {"name": "changed", "args": ["latest_backup"], "exit": 1, "calls": [{"tool": "capability_call", "args": {"name": "latest_backup", "args": {}, "wait_secs": {"$any": 1}}, "error": {"code": "capability_changed", "message": "changed"}}]},
    ],
    "google-flights": [
        {"args": ["studio", "2027-02-15"], "calls": [{"tool": "exec_run", "machine": "studio", "args": FLIGHTS, "ok": ran(json.dumps({"searched_at": "x", "date": "2027-02-15", "flights": [
            flight("FD397", "Thai AirAsia", "12:05", "Don Mueang International Airport", 96), flight("ID7633", "Batik Air", "14:20", "Don Mueang International Airport", 104), flight("TG432", "Thai Airways", "16:15", "Suvarnabhumi Airport", 171)]}) + "\n", ms=6200)}]},
        {"name": "fails", "args": ["studio", "2027-02-15"], "exit": 1, "calls": [{"tool": "exec_run", "machine": "studio", "args": FLIGHTS, "ok": ran("", "uvx: not found", 127)}]},
    ],
}

if __name__ == "__main__":
    for example, cases in STORIES.items():
        (HERE / "fixtures" / f"{example}.json").write_text(json.dumps({"machines": MACHINES, "cases": cases}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
