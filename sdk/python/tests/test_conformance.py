"""The carrier conformance suite (developer SDK S3b): every vector of `exports/sdk/vectors/carrier.json`, written
from Rust, against every carrier of this package."""

from __future__ import annotations

import asyncio
import json
from collections.abc import Iterator
from typing import Any

import httpx
import pytest

import cmdop
from cmdop.carriers import Carrier, HttpCarrier, Json, MemoryCarrier

from vectors import NEWER, VECTORS, differences, door_at, run_vector

def is_answer(line: Json) -> bool:
    return "ok" in line or "error" in line or "sealed" in line


def memory(v: dict[str, Any], sent: list[Json]) -> Carrier:
    def serve(req: Json) -> Iterator[Json]:
        sent.append(req)
        yield from door_at(v, len(sent) - 1)
        if not any(is_answer(line) for line in v["door"]):
            raise ConnectionError("connection dropped")

    return MemoryCarrier(serve)


def http(v: dict[str, Any], sent: list[Json]) -> Carrier:
    def handler(r: httpx.Request) -> httpx.Response:
        sent.append(json.loads(r.content))
        door = door_at(v, len(sent) - 1)
        answer = next((line for line in door if is_answer(line)), None)

        def body() -> Iterator[bytes]:
            for line in door:
                yield (json.dumps(line) + "\n").encode()
            if answer is None:
                raise httpx.ReadError("connection dropped")

        if not r.url.path.endswith("/call/stream"):
            if answer is None:
                return httpx.Response(502, text="")
            return httpx.Response(200 if "ok" in answer else 400, json=answer)
        return httpx.Response(200, content=body(), headers={"content-type": "application/x-ndjson"})

    return HttpCarrier("https://door.test", "cmdop_test", transport=httpx.MockTransport(handler))


@pytest.mark.parametrize("make", [memory, http], ids=["memory", "http"])
@pytest.mark.parametrize("v", [*VECTORS, *NEWER], ids=lambda v: v["name"])
def test_vector(v: dict[str, Any], make: Any) -> None:
    sent: list[Json] = []
    assert differences(v, run_vector(v, cmdop.connect(carrier=make(v, sent)))) == []
    want = v["expect"].get("sent")
    if want:
        assert [{"tool": r["tool"], "args": r["args"]} for r in sent] == want


@pytest.mark.parametrize("v", [v for v in VECTORS if v.get("form")], ids=lambda v: v["name"])
def test_vector_awaited(v: dict[str, Any]) -> None:
    sent: list[Json] = []

    def serve(req: Json) -> Iterator[Json]:
        sent.append(req)
        yield from door_at(v, len(sent) - 1)

    async def go() -> tuple[str, list[dict[str, str]], Any]:
        args = v["call"]["args"]
        async with cmdop.connect_async(carrier=cmdop.AsyncMemoryCarrier(serve)) as c:
            try:
                return "ok", [], await c.capability(args["name"], args["args"])
            except cmdop.CmdopError as e:
                return e.code, [], None

    assert differences(v, asyncio.run(go())) == []
    assert [{"tool": r["tool"], "args": r["args"]} for r in sent] == v["expect"]["sent"]
