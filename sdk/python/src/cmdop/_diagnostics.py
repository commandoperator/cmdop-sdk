"""Small, per-attempt HTTP observations, separate from the wire answer."""
from __future__ import annotations

import re
from dataclasses import dataclass, replace
from datetime import datetime, timezone
from typing import Any, Literal

from .generated.call import ERROR_CODES

Operation = Literal["call", "stream", "machines"]
Reason = Literal["contract_answer", "contract_error", "transport_failed", "transport_timeout",
                 "response_invalid", "stream_invalid", "stream_incomplete", "cancelled"]
Effect = Literal["unknown", "not_started"]

# Only the current server's request-id forms. The observed header is a
# correlation hint, not an authenticated execution or identity assertion.
_REQUEST_ID = re.compile(r"(?:[A-Za-z0-9_-]{22}|local-[1-9][0-9]{0,19})")


@dataclass(frozen=True)
class AttemptDiagnostic:
    """Opt-in safe error receipt; never includes the request or response body.

    An observed HTTP response (even a refusal) is not proof of whether the
    remote operation started or ended. Do not use this receipt to retry.
    """

    operation: Operation
    observed_utc: str
    reason: Reason
    request_id: str | None
    http_status: int | None
    code: str | None = None
    effect: Effect = "unknown"
    origin: Literal["sdk_http"] = "sdk_http"
    schema: Literal[1] = 1


def utc_now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="milliseconds").replace("+00:00", "Z")


def request_id(value: str | None) -> str | None:
    return value if value is not None and _REQUEST_ID.fullmatch(value) else None


def known_code(value: str) -> str | None:
    return value if value in ERROR_CODES else None


class ObservedAnswer(dict[str, Any]):
    """Private adapter metadata, not an extra JSON field or shared last-call state."""

    def __init__(self, answer: dict[str, Any], diagnostic: AttemptDiagnostic) -> None:
        super().__init__(answer)
        self.diagnostic = diagnostic


def diagnostic_of(answer: dict[str, Any], code: str) -> AttemptDiagnostic | None:
    if isinstance(answer, ObservedAnswer):
        return replace(answer.diagnostic, observed_utc=utc_now(), reason="contract_error", code=known_code(code))
    return None


def inherit_observation(original: dict[str, Any], opened: dict[str, Any]) -> dict[str, Any]:
    if isinstance(original, ObservedAnswer):
        return ObservedAnswer(opened, original.diagnostic)
    return opened
