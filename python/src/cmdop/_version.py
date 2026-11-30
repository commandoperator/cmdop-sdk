"""This package's installed version, read from its distribution metadata: the version pip or uv installed. A copy
that is not installed as a package has none, and says so with `None` rather than a made-up number. A machine's own
program version is a different thing: `sys_info` returns it as `program`."""

from __future__ import annotations

from importlib.metadata import PackageNotFoundError, version


def _installed() -> str | None:
    try:
        return version("cmdop")
    except PackageNotFoundError:
        return None


__version__: str | None = _installed()
