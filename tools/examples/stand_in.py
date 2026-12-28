"""A stand-in for a CMDOP server on this computer: it answers one example from its fixture and checks every call.

It speaks the SDK's HTTP carrier (`GET /api/v1/machines`, `POST /api/v1/call`, `POST /api/v1/call/stream`). Nothing real
is behind it. What it does not expect is refused and remembered, so a program cannot call anything a fixture does not name.
"""

import base64
import hashlib
import json
import re
import threading
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer


def matches(want, got):
    """Whether an argument is what the fixture says. {"$re": …} a pattern, {"$has": […]} words inside, {"$any": 1} anything."""
    if isinstance(want, dict):
        if "$any" in want:
            return True
        if "$re" in want:
            return re.fullmatch(want["$re"], str(got)) is not None
        if "$has" in want:
            return isinstance(got, str) and all(word in got for word in want["$has"])
        return isinstance(got, dict) and set(want) == set(got) and all(matches(want[key], got[key]) for key in want)
    if isinstance(want, list):
        return isinstance(got, list) and len(want) == len(got) and all(map(matches, want, got))
    return want == got and type(want) is type(got)


class StandIn(ThreadingHTTPServer):
    daemon_threads = True

    def __init__(self, fixture, case):
        super().__init__(("127.0.0.1", 0), Handler)
        self.machines = fixture["machines"]
        self.expected = [dict(call, used=0) for call in case.get("calls", [])]
        self.uploads, self.wrong = {}, []
        self.lock = threading.Lock()

    @property
    def url(self):
        return f"http://127.0.0.1:{self.server_address[1]}"

    def missed(self):
        return [f"{call['tool']} on {call.get('machine')} was never called" for call in self.expected if not call["used"] and not call.get("optional")]

    def answer(self, request):
        tool, args = request.get("tool"), {key: value for key, value in (request.get("args") or {}).items() if value is not None}
        machine = request.get("machine")
        with self.lock:
            if tool.startswith("fs_upload_"):
                return self.upload(tool, machine, args)
            for call in self.expected:
                if call["tool"] == tool and call.get("machine") == machine and matches(call.get("args", {}), args):
                    replies = call["replies"] if "replies" in call else [call]
                    reply = replies[min(call["used"], len(replies) - 1)]
                    call["used"] += 1
                    return self.fill(reply, args)
            self.wrong.append(f"unexpected call: {tool} on {machine} with {json.dumps(args)[:400]}")
            return {"error": {"code": "bad_args", "message": f"the fixture does not expect {tool} on {machine}"}}

    def fill(self, reply, args):
        """`$path` in an answer is the path that was asked for; sizes and checksums of written data are the real ones."""
        out = {key: reply[key] for key in ("ok", "error", "chunks") if key in reply}
        text = json.dumps(out)
        if "$path" in text:
            text = text.replace('"$path"', json.dumps(args.get("path")))
        return json.loads(text)

    def upload(self, tool, machine, args):
        """One upload as the SDK's helper does it: begin, chunks, commit, with real sizes and checksums."""
        path = args.get("path") or self.uploads.get(args.get("transfer"), {}).get("path")
        call = next((c for c in self.expected if c["tool"] == "fs_upload" and c["machine"] == machine and matches(c["path"], path)), None)
        if call is None:
            self.wrong.append(f"unexpected {tool} on {machine}: {path}")
            return {"error": {"code": "denied", "message": "the fixture does not expect this upload"}}
        call["used"] += 1
        if "error" in call:
            return {"error": call["error"]}
        if tool == "fs_upload_begin":
            self.uploads.setdefault(args["transfer"], {"path": args["path"], "size": args["size"], "sha256": args["sha256"], "data": b"", "state": "uploading"})
        up = self.uploads[args["transfer"]]
        if tool == "fs_upload_chunk":
            data = base64.b64decode(args["data"])
            if args["offset"] != len(up["data"]) or hashlib.sha256(data).hexdigest() != args["sha256"]:
                return {"error": {"code": "bad_args", "message": "wrong offset or checksum"}}
            up["data"] += data
        if tool == "fs_upload_commit":
            if hashlib.sha256(up["data"]).hexdigest() != up["sha256"]:
                return {"error": {"code": "failed", "message": "wrong checksum"}}
            up["state"] = "committed"
        out = {"transfer": args["transfer"], "path": up["path"], "size": up["size"], "sha256": up["sha256"], "offset": len(up["data"]),
               "state": up["state"], "chunk_max_bytes": 1 << 20, "expires_at": 4_000_000_000}
        if up["state"] == "committed":
            out["receipt"] = {"created": True, "path": up["path"], "size": up["size"], "sha256": up["sha256"]}
        return {"ok": out}


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *_):
        pass

    def send(self, body, kind="application/json"):
        self.send_response(200)
        self.send_header("content-type", kind)
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.headers.get("authorization") != "Bearer stand-in" or self.path != "/api/v1/machines":
            return self.send(json.dumps({"error": {"code": "denied", "message": "no"}}).encode())
        self.send(json.dumps(self.server.machines).encode())

    def do_POST(self):
        request = json.loads(self.rfile.read(int(self.headers.get("content-length") or 0)))
        reply = self.server.answer(request)
        chunks = reply.pop("chunks", [])
        if self.path == "/api/v1/call/stream":
            lines = [{"seq": seq, "chunk": chunk} for seq, chunk in enumerate(chunks)] + [reply]
            return self.send("".join(json.dumps(line) + "\n" for line in lines).encode(), "application/x-ndjson")
        self.send(json.dumps(reply).encode())


def serve(fixture, case):
    server = StandIn(fixture, case)
    threading.Thread(target=server.serve_forever, kwargs={"poll_interval": 0.02}, daemon=True).start()
    return server
