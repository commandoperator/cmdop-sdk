"""HTTP + NDJSON: the existing call, stream and machine-list carrier.

Observe response identity before reading the body, so body/stream failures
retain the header. Do not add data to wire answers or automatically log it.
"""
from __future__ import annotations

import json
from collections.abc import AsyncIterator, Iterator
from typing import Any

import httpx

from .._diagnostics import AttemptDiagnostic, ObservedAnswer, Operation, Reason, request_id, utc_now
from .._errors import CarrierError
from .._version import __version__
from ..generated.call import ENVELOPE_MAX_BYTES
from ._carrier import Json, is_answer

SLACK_SECS = 10.0
LONGEST_SECS = 620.0
CLIENT = f"python/{__version__}" if __version__ else "python"


def _headers(token: str) -> dict[str, str]:
    return {
        "authorization": f"Bearer {token}",
        "content-type": "application/json",
        "x-cmdop": "1",
        "x-cmdop-client": CLIENT,
    }


def _timeout(req: Json) -> httpx.Timeout:
    ms = req.get("deadline_ms")
    wait = (ms / 1000 if isinstance(ms, (int, float)) else LONGEST_SECS) + SLACK_SECS
    return httpx.Timeout(wait, connect=10.0)


class _Attempt:
    def __init__(self, operation: Operation) -> None:
        self.operation: Operation = operation
        self.request_id: str | None = None
        self.status: int | None = None

    def observe(self, response: httpx.Response) -> None:
        self.request_id = request_id(response.headers.get("x-request-id"))
        self.status = response.status_code

    def receipt(self, reason: Reason) -> AttemptDiagnostic:
        return AttemptDiagnostic(self.operation, utc_now(), reason, self.request_id, self.status)

    def answer(self, value: Json) -> Json:
        return ObservedAnswer(value, self.receipt("contract_answer"))

    def failure(self, reason: Reason, message: str) -> CarrierError:
        return CarrierError("http", message, diagnostic=self.receipt(reason))

    def transport_failure(self, error: httpx.RequestError) -> CarrierError:
        if isinstance(error, httpx.TimeoutException):
            return self.failure("transport_timeout", "the HTTP attempt timed out")
        return self.failure("transport_failed", "the HTTP attempt did not return a complete response")

    def too_large(self, error: httpx.RequestError, req: Json) -> Json | None:
        """A server that refuses a call for its size may close the connection while the call is still being sent, and then the
        answer can be lost. When that happens to a call above the contract's limit, this is the reason to name."""
        if isinstance(error, httpx.TimeoutException):
            return None
        size = len(json.dumps(req, ensure_ascii=False, separators=(",", ":")).encode())
        if size <= ENVELOPE_MAX_BYTES:
            return None
        message = f"the connection ended while a call of {size} bytes was sent; one call may hold {ENVELOPE_MAX_BYTES} bytes"
        return self.answer({"error": {"code": "too_large", "message": message}})


def _answer(res: httpx.Response, attempt: _Attempt) -> Json:
    try:
        body: Any = res.json()
    except ValueError:
        raise attempt.failure("response_invalid", f"server answered {res.status_code} without JSON") from None
    if not isinstance(body, dict) or not is_answer(body):  # pyright: ignore[reportUnknownArgumentType]
        raise attempt.failure("response_invalid", f"server answered {res.status_code} without a call answer")
    return attempt.answer(body)  # pyright: ignore[reportUnknownArgumentType]


def _rows(res: httpx.Response, attempt: _Attempt) -> Json:
    try:
        body: Any = res.json()
    except ValueError:
        raise attempt.failure("response_invalid", f"server answered {res.status_code} without JSON for the machine list") from None
    if isinstance(body, dict) and is_answer(body):  # pyright: ignore[reportUnknownArgumentType]
        return attempt.answer(body)  # pyright: ignore[reportUnknownArgumentType]
    ok = res.is_success and isinstance(body, list)
    if not ok or not all(isinstance(r, dict) and isinstance(r.get("id"), str) and isinstance(r.get("name"), str) and isinstance(r.get("online"), bool) for r in body):  # pyright: ignore
        raise attempt.failure("response_invalid", f"server answered {res.status_code} without a machine list")
    return attempt.answer({"ok": body})


def _line(text: str, attempt: _Attempt) -> Json | None:
    text = text.strip()
    if not text:
        return None
    try:
        value: Any = json.loads(text)
    except ValueError:
        raise attempt.failure("stream_invalid", "a stream line is not valid JSON") from None
    if not isinstance(value, dict):
        raise attempt.failure("stream_invalid", "a stream line is not an object")
    # Output pieces carry no attempt metadata; only the terminal answer
    # needs it. Avoid a copy and timestamp allocation for every chunk.
    line: Json = value  # pyright: ignore[reportUnknownVariableType]
    return attempt.answer(line) if is_answer(line) else line


class HttpCarrier:
    name = "http"

    def __init__(self, url: str, token: str, transport: httpx.BaseTransport | None = None) -> None:
        self._http = httpx.Client(base_url=url.rstrip("/"), headers=_headers(token), transport=transport)

    def call(self, req: Json) -> Json:
        attempt = _Attempt("call")
        try:
            with self._http.stream("POST", "/api/v1/call", json=req, timeout=_timeout(req)) as res:
                attempt.observe(res)
                res.read()
                return _answer(res, attempt)
        except httpx.RequestError as e:
            refused = attempt.too_large(e, req)
            if refused is None:
                raise attempt.transport_failure(e) from None
            return refused

    def stream(self, req: Json) -> Iterator[Json]:
        attempt = _Attempt("stream")
        try:
            with self._http.stream("POST", "/api/v1/call/stream", json=req, timeout=_timeout(req)) as res:
                attempt.observe(res)
                if not res.is_success:
                    res.read()
                    yield _answer(res, attempt)
                    return
                for text in res.iter_lines():
                    line = _line(text, attempt)
                    if line is not None:
                        yield line
                        if is_answer(line):
                            return
                raise attempt.failure("stream_incomplete", "the stream ended without an answer")
        except httpx.RequestError as e:
            refused = attempt.too_large(e, req) if attempt.status is None or attempt.status >= 300 else None
            if refused is None:
                raise attempt.transport_failure(e) from None
            yield refused

    def machines(self) -> Json:
        attempt = _Attempt("machines")
        try:
            with self._http.stream("GET", "/api/v1/machines") as res:
                attempt.observe(res)
                res.read()
                return _rows(res, attempt)
        except httpx.RequestError as e:
            raise attempt.transport_failure(e) from None

    def close(self) -> None:
        self._http.close()


class AsyncHttpCarrier:
    name = "http"

    def __init__(self, url: str, token: str, transport: httpx.AsyncBaseTransport | None = None) -> None:
        self._http = httpx.AsyncClient(base_url=url.rstrip("/"), headers=_headers(token), transport=transport)

    async def call(self, req: Json) -> Json:
        attempt = _Attempt("call")
        try:
            async with self._http.stream("POST", "/api/v1/call", json=req, timeout=_timeout(req)) as res:
                attempt.observe(res)
                await res.aread()
                return _answer(res, attempt)
        except httpx.RequestError as e:
            refused = attempt.too_large(e, req)
            if refused is None:
                raise attempt.transport_failure(e) from None
            return refused

    async def stream(self, req: Json) -> AsyncIterator[Json]:
        attempt = _Attempt("stream")
        try:
            async with self._http.stream("POST", "/api/v1/call/stream", json=req, timeout=_timeout(req)) as res:
                attempt.observe(res)
                if not res.is_success:
                    await res.aread()
                    yield _answer(res, attempt)
                    return
                async for text in res.aiter_lines():
                    line = _line(text, attempt)
                    if line is not None:
                        yield line
                        if is_answer(line):
                            return
                raise attempt.failure("stream_incomplete", "the stream ended without an answer")
        except httpx.RequestError as e:
            refused = attempt.too_large(e, req) if attempt.status is None or attempt.status >= 300 else None
            if refused is None:
                raise attempt.transport_failure(e) from None
            yield refused

    async def machines(self) -> Json:
        attempt = _Attempt("machines")
        try:
            async with self._http.stream("GET", "/api/v1/machines") as res:
                attempt.observe(res)
                await res.aread()
                return _rows(res, attempt)
        except httpx.RequestError as e:
            raise attempt.transport_failure(e) from None

    async def close(self) -> None:
        await self._http.aclose()
