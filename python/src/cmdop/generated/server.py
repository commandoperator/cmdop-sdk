# Generated from cmdop/crates/tools/tools.schema.json (sha256 4cc20d0581dab654, cmdop 0.1.32) by exports/sdk/gen/gen.ts. Do not edit.
"""The tools the server answers itself, as methods of `Client` and `AsyncClient`. No machine, never sealed."""

from __future__ import annotations

from typing import Any

from typing_extensions import Unpack

from . import server_args as sa
from . import server_models as sm

SERVER_TOOLS: dict[str, str] = {
    "docs_read": "Read the docs",
    "feedback_send": "Tell CMDOP's developers",
    "fs_share": "Share a file",
    "history_search": "Search history",
    "machines_list": "List machines",
    "preview_open": "Open a preview in your browser",
    "previews_list": "List previews",
    "showtime_guide": "Showtime guide",
    "tasks_list": "List running work",
}
"""Every server tool and its title."""


class ServerTools:
    def _server(self, name: str, args: dict[str, Any], out: Any, deadline: float | None) -> Any:
        raise NotImplementedError

    def docs_read(self, *, deadline: float | None = None, **args: Unpack[sa.DocsReadArgs]) -> str:
        """Call before answering how CMDOP works, is set up or is priced: no `path` lists the pages of docs.cmdop.ai; a `path` returns one as Markdown."""
        return self._server("docs_read", dict(args), str, deadline)

    def feedback_send(self, *, deadline: float | None = None, **args: Unpack[sa.FeedbackSendArgs]) -> sm.FeedbackSendOut:
        """Report a problem, friction, idea or wrong docs you hit while using CMDOP to its developers. Read docs_read help/agent-feedback first; never include secrets or file contents."""
        return self._server("feedback_send", dict(args), sm.FeedbackSendOut, deadline)

    def fs_share(self, *, deadline: float | None = None, **args: Unpack[sa.FsShareArgs]) -> sm.FsShareOut:
        """A link for the user to one file of a computer, opened on their CMDOP page; audio and video play there. Lasts 1h, 1d (default) or 7d."""
        return self._server("fs_share", dict(args), sm.FsShareOut, deadline)

    def history_search(self, *, deadline: float | None = None, **args: Unpack[sa.HistorySearchArgs]) -> sm.HistorySearchOut:
        """Past tasks, calls and agent sessions by machine, author, task, time and text, newest first. Call arguments: journal_search."""
        return self._server("history_search", dict(args), sm.HistorySearchOut, deadline)

    def machines_list(self, *, deadline: float | None = None, **args: Unpack[sa.MachinesListArgs]) -> list[sm.MachineRow]:
        """The owner's machines: name, id, `state` (online, stale, paused, offline), `last_seen`, `activity`, `tools`, build, `behind`. Only online ones take calls."""
        return self._server("machines_list", dict(args), list[sm.MachineRow], deadline)

    def preview_open(self, *, deadline: float | None = None, **args: Unpack[sa.PreviewOpenArgs]) -> sm.PreviewOpenOut:
        """Needs http. A secret 10-minute link to see a preview in your own browser."""
        return self._server("preview_open", dict(args), sm.PreviewOpenOut, deadline)

    def previews_list(self, *, deadline: float | None = None, **args: Unpack[sa.PreviewsListArgs]) -> list[sm.PreviewRow]:
        """Needs http. Previews: address, port, visibility, share links (never the link)."""
        return self._server("previews_list", dict(args), list[sm.PreviewRow], deadline)

    def showtime_guide(self, *, deadline: float | None = None, **args: Unpack[sa.ShowtimeGuideArgs]) -> str:
        """Call when the user asks to see what CMDOP can do (a demo or a show), or offer it to a user new to CMDOP: returns a guide for a short live demonstration on their machines."""
        return self._server("showtime_guide", dict(args), str, deadline)

    def tasks_list(self, *, deadline: float | None = None, **args: Unpack[sa.TasksListArgs]) -> sm.TasksListOut:
        """Running work by author: `tasks` started through cmdop, `outside` other processes per machine (agent:claude-code, agent:codex, user). Ended: history_search."""
        return self._server("tasks_list", dict(args), sm.TasksListOut, deadline)


class AsyncServerTools:
    async def _server(self, name: str, args: dict[str, Any], out: Any, deadline: float | None) -> Any:
        raise NotImplementedError

    async def docs_read(self, *, deadline: float | None = None, **args: Unpack[sa.DocsReadArgs]) -> str:
        """Call before answering how CMDOP works, is set up or is priced: no `path` lists the pages of docs.cmdop.ai; a `path` returns one as Markdown."""
        return await self._server("docs_read", dict(args), str, deadline)

    async def feedback_send(self, *, deadline: float | None = None, **args: Unpack[sa.FeedbackSendArgs]) -> sm.FeedbackSendOut:
        """Report a problem, friction, idea or wrong docs you hit while using CMDOP to its developers. Read docs_read help/agent-feedback first; never include secrets or file contents."""
        return await self._server("feedback_send", dict(args), sm.FeedbackSendOut, deadline)

    async def fs_share(self, *, deadline: float | None = None, **args: Unpack[sa.FsShareArgs]) -> sm.FsShareOut:
        """A link for the user to one file of a computer, opened on their CMDOP page; audio and video play there. Lasts 1h, 1d (default) or 7d."""
        return await self._server("fs_share", dict(args), sm.FsShareOut, deadline)

    async def history_search(self, *, deadline: float | None = None, **args: Unpack[sa.HistorySearchArgs]) -> sm.HistorySearchOut:
        """Past tasks, calls and agent sessions by machine, author, task, time and text, newest first. Call arguments: journal_search."""
        return await self._server("history_search", dict(args), sm.HistorySearchOut, deadline)

    async def machines_list(self, *, deadline: float | None = None, **args: Unpack[sa.MachinesListArgs]) -> list[sm.MachineRow]:
        """The owner's machines: name, id, `state` (online, stale, paused, offline), `last_seen`, `activity`, `tools`, build, `behind`. Only online ones take calls."""
        return await self._server("machines_list", dict(args), list[sm.MachineRow], deadline)

    async def preview_open(self, *, deadline: float | None = None, **args: Unpack[sa.PreviewOpenArgs]) -> sm.PreviewOpenOut:
        """Needs http. A secret 10-minute link to see a preview in your own browser."""
        return await self._server("preview_open", dict(args), sm.PreviewOpenOut, deadline)

    async def previews_list(self, *, deadline: float | None = None, **args: Unpack[sa.PreviewsListArgs]) -> list[sm.PreviewRow]:
        """Needs http. Previews: address, port, visibility, share links (never the link)."""
        return await self._server("previews_list", dict(args), list[sm.PreviewRow], deadline)

    async def showtime_guide(self, *, deadline: float | None = None, **args: Unpack[sa.ShowtimeGuideArgs]) -> str:
        """Call when the user asks to see what CMDOP can do (a demo or a show), or offer it to a user new to CMDOP: returns a guide for a short live demonstration on their machines."""
        return await self._server("showtime_guide", dict(args), str, deadline)

    async def tasks_list(self, *, deadline: float | None = None, **args: Unpack[sa.TasksListArgs]) -> sm.TasksListOut:
        """Running work by author: `tasks` started through cmdop, `outside` other processes per machine (agent:claude-code, agent:codex, user). Ended: history_search."""
        return await self._server("tasks_list", dict(args), sm.TasksListOut, deadline)
