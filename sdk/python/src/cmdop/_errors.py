"""The one error a call raises. Decide by `code`, never by the message."""

from __future__ import annotations

from typing import Any

from ._diagnostics import AttemptDiagnostic


class CmdopError(Exception):
    """A call returned no result: refused, failed, timed out, cancelled. `code` is one of `ERROR_CODES`."""

    # A traceback names the class as a program imports it.
    __module__ = "cmdop"

    def __init__(self, code: str, message: str, details: dict[str, Any] | None = None, *, diagnostic: AttemptDiagnostic | None = None) -> None:
        super().__init__(f"{code}: {message}")
        self.code = code
        self.message = message
        self.details = details
        self.diagnostic = diagnostic


class CarrierError(Exception):
    """A carrier could not reach the door or read what came back: not a contract answer."""

    __module__ = "cmdop"

    def __init__(self, carrier: str, message: str, *, diagnostic: AttemptDiagnostic | None = None) -> None:
        super().__init__(f"{carrier}: {message}")
        self.carrier = carrier
        self.diagnostic = diagnostic
