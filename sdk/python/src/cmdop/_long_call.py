"""A capability that takes minutes, as one call with one answer. No proxy and few clients keep a silent request open that
long, so the server is asked to hand the call over after 45 seconds (`wait_secs`), and `capability_result` is asked for
its result until it ends. Nothing is started twice: only the look for a result is repeated.

A capability that its owner declared `long` runs as a task without a time limit. Past the deadline it goes on, so the
answer is then the server's `{"state": "running", "call": …, "task": …}` and no error; `capability_result` looks again.

`LongCall` says what to send next; the sync and the async client only carry it.
"""

from __future__ import annotations

import math
import time
from typing import Any, cast

from .carriers import Json

LONG_DEADLINE_SECS = 600.0
"""How long a caller waits who names no deadline: as long as a capability may take."""
WAIT_SECS = 45
"""The longest one request waits, the server's own bound."""
SLACK_SECS = 15.0
"""What a request may take beyond its wait before it counts as lost."""
TRIES = 3
"""Looks for a result that may be lost on the way, one after the other."""
PAUSE_SECS = 1.0
"""The pause between them."""
STOP_SECS = 3.0
"""The longest a cancelled caller is held to tell the server."""


def _is_older(answer: Json) -> bool:
    """A server from before the hand-over refuses the argument by this text, before it runs anything."""
    if "error" not in answer:
        return False
    e: Json = answer["error"]
    return e.get("code") == "bad_args" and "unknown field `wait_secs`" in str(e.get("message"))


class LongCall:
    """One call. Send `request()` and `take()` its answer until `answer` is there."""

    def __init__(self, tool: str, args: dict[str, Any], deadline: float | None) -> None:
        self.answer: Json | None = None
        self._tool = tool
        self._args = args
        self._deadline = max(0.0, LONG_DEADLINE_SECS if deadline is None else deadline)
        self._end = time.monotonic() + self._deadline
        self._older = False
        self._call: str | None = None
        self._lost = 0

    def request(self) -> Json:
        """What to send now. The deadline goes with the call: past it the server stops it."""
        wait = min(WAIT_SECS, max(0, math.ceil(self._end - time.monotonic())))
        if self._call is not None:
            return {
                "tool": "capability_result",
                "args": {"call": self._call, "wait_secs": wait},
                "deadline_ms": round((wait + SLACK_SECS) * 1000),
            }
        args = self._args if self._older else {**self._args, "wait_secs": wait}
        return {"tool": self._tool, "args": args, "deadline_ms": round(self._deadline * 1000)}

    def take(self, answer: Json) -> None:
        self._lost = 0
        if self._call is None and not self._older and _is_older(answer):
            self._older = True
            return
        running = answer.get("running")
        if not isinstance(running, str):
            self.answer = answer
            return
        self._call = running
        if time.monotonic() >= self._end:
            ok = answer.get("ok")
            if isinstance(ok, dict) and isinstance(cast("Json", ok).get("task"), int):
                self.answer = answer
                return
            self.answer = {"error": {"code": "timed_out", "message": f"no result within {self._deadline:g} s"}}

    def again(self) -> bool:
        """The request was lost on the way: whether to send another. Never for the call itself, which may have run."""
        self._lost += 1
        return self._call is not None and self._lost < TRIES

    def stop(self) -> Json | None:
        """The caller stopped waiting: what stops a call that goes on without it. Best effort: it ends at its deadline
        anyway."""
        if self._call is None or self.answer is not None:
            return None
        return {
            "tool": "capability_result",
            "args": {"call": self._call, "wait_secs": 0, "stop": True},
            "deadline_ms": round(STOP_SECS * 1000),
        }
