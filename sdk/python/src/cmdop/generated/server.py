# Generated from cmdop/crates/tools/tools.schema.json (sha256 87494f6d6f734a2c, cmdop 0.1.87) by exports/sdk/gen/gen.ts. Do not edit.
"""The tools the server answers itself, as methods of `Client` and `AsyncClient`. No machine, never sealed.
`capability_call` goes on to a machine, so a client that seals refuses it."""

from __future__ import annotations

from collections.abc import Mapping
from typing import Any

from typing_extensions import Unpack

from . import server_args as sa
from . import server_models as sm

SERVER_TOOLS: dict[str, str] = {
    "access_get": "Show your access",
    "access_reduce": "Give up access",
    "capabilities_list": "List capabilities",
    "capability_call": "Run a capability",
    "capability_describe": "Describe a capability",
    "capability_result": "Get a capability's result",
    "docs_read": "Read the docs",
    "feedback_send": "Tell CMDOP's developers",
    "fs_share": "Share a file",
    "history_search": "Search history",
    "machine_info": "Show one machine",
    "machines_list": "List machines",
    "page_link": "Link to Workspace",
    "preview_open": "Open a preview in your browser",
    "previews_list": "List previews",
    "showtime_guide": "Showtime guide",
    "tasks_list": "List running work",
}
"""Every server tool and its title."""


class ServerTools:
    def _server(self, name: str, args: dict[str, Any], out: Any, deadline: float | None) -> Any:
        raise NotImplementedError

    def _form(self, name: str, args: dict[str, Any], deadline: float | None) -> Any:
        raise NotImplementedError

    def access_get(self, *, deadline: float | None = None, **args: Unpack[sa.AccessGetArgs]) -> sm.AccessGetOut:
        """Your own access: classes, machines, expiry, what is missing. Look here when denied."""
        return self._server("access_get", dict(args), sm.AccessGetOut, deadline)

    def access_reduce(self, *, deadline: float | None = None, **args: Unpack[sa.AccessReduceArgs]) -> sm.AccessReduceOut:
        """Give up access when the user asks. Only the owner gives it back."""
        return self._server("access_reduce", dict(args), sm.AccessReduceOut, deadline)

    def capabilities_list(self, *, deadline: float | None = None, **args: Unpack[sa.CapabilitiesListArgs]) -> list[sm.CapabilityRow]:
        """Owner functions you may run on online machines: name, machine, risk, `state` (changed: waits for the owner)."""
        return self._server("capabilities_list", dict(args), list[sm.CapabilityRow], deadline)

    def capability_call(self, *, deadline: float | None = None, **args: Unpack[sa.CapabilityCallArgs]) -> Any:
        """Run a capability from capabilities_list by `name` with `args` (see capability_describe)."""
        return self._server("capability_call", dict(args), Any, deadline)

    def capability_describe(self, *, deadline: float | None = None, **args: Unpack[sa.CapabilityDescribeArgs]) -> sm.CapabilityDescribeOut:
        """A capability's input and output schemas and time limit."""
        return self._server("capability_describe", dict(args), sm.CapabilityDescribeOut, deadline)

    def capability_result(self, *, deadline: float | None = None, **args: Unpack[sa.CapabilityResultArgs]) -> Any:
        """The result of a capability that answered `running`, by its `call`. Ask again while it runs."""
        return self._server("capability_result", dict(args), Any, deadline)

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
        """Past tasks, calls and agent sessions by machine, author, task, time and text. Call arguments: journal_search."""
        return self._server("history_search", dict(args), sm.HistorySearchOut, deadline)

    def machine_info(self, *, deadline: float | None = None, **args: Unpack[sa.MachineInfoArgs]) -> sm.MachineInfoOut:
        """One machine: its row and sys_info, offline too."""
        return self._server("machine_info", dict(args), sm.MachineInfoOut, deadline)

    def machines_list(self, *, deadline: float | None = None, **args: Unpack[sa.MachinesListArgs]) -> list[sm.MachineRow]:
        """The owner's machines: name, id, `state` (online, stale, paused, offline), `last_seen`, `activity`, `tools`, build, `behind`, `link`. Only online ones take calls."""
        return self._server("machines_list", dict(args), list[sm.MachineRow], deadline)

    def page_link(self, *, deadline: float | None = None, **args: Unpack[sa.PageLinkArgs]) -> sm.PageLinkOut:
        """Link to a Workspace page or record, for the user."""
        return self._server("page_link", dict(args), sm.PageLinkOut, deadline)

    def preview_open(self, *, deadline: float | None = None, **args: Unpack[sa.PreviewOpenArgs]) -> sm.PreviewOpenOut:
        """Open a name from previews_list in your own browser. Navigate to the returned URL. A private link signs you in as this agent for that preview. Keep it secret; open within 10 min."""
        return self._server("preview_open", dict(args), sm.PreviewOpenOut, deadline)

    def previews_list(self, *, deadline: float | None = None, **args: Unpack[sa.PreviewsListArgs]) -> list[sm.PreviewRow]:
        """Find previews on machines you can reach. Needs 'Open previews' (http). To test one, pass its name to preview_open."""
        return self._server("previews_list", dict(args), list[sm.PreviewRow], deadline)

    def showtime_guide(self, *, deadline: float | None = None, **args: Unpack[sa.ShowtimeGuideArgs]) -> str:
        """Call when the user asks to see what CMDOP can do (a demo or a show), or offer it to a user new to CMDOP: returns a guide for a short live demonstration on their machines."""
        return self._server("showtime_guide", dict(args), str, deadline)

    def tasks_list(self, *, deadline: float | None = None, **args: Unpack[sa.TasksListArgs]) -> sm.TasksListOut:
        """Running work by author: `tasks` started through cmdop, `outside` other processes per machine (agent:claude-code, agent:codex, user). Ended: history_search."""
        return self._server("tasks_list", dict(args), sm.TasksListOut, deadline)

    def capability(
        self, name: str, args: Mapping[str, Any] | None = None, *, machine: str | None = None, deadline: float | None = None
    ) -> Any:
        """Runs a function the owner of a machine declared and granted to this token; its answer as JSON, also when it takes minutes. `machine`: only when granted on more than one. `deadline`: how long to wait, ten minutes by default; past it, or when you stop waiting, the call is stopped. A function its owner declared `long` is a task without a time limit: past `deadline` it goes on, the answer says `running` with its `call`, and `capability_result` looks again."""
        call: dict[str, Any] = {"name": name, "args": dict(args or {})}
        if machine is not None:
            call["machine"] = machine
        return self._form("capability_call", call, deadline)


class AsyncServerTools:
    async def _server(self, name: str, args: dict[str, Any], out: Any, deadline: float | None) -> Any:
        raise NotImplementedError

    async def _form(self, name: str, args: dict[str, Any], deadline: float | None) -> Any:
        raise NotImplementedError

    async def access_get(self, *, deadline: float | None = None, **args: Unpack[sa.AccessGetArgs]) -> sm.AccessGetOut:
        """Your own access: classes, machines, expiry, what is missing. Look here when denied."""
        return await self._server("access_get", dict(args), sm.AccessGetOut, deadline)

    async def access_reduce(self, *, deadline: float | None = None, **args: Unpack[sa.AccessReduceArgs]) -> sm.AccessReduceOut:
        """Give up access when the user asks. Only the owner gives it back."""
        return await self._server("access_reduce", dict(args), sm.AccessReduceOut, deadline)

    async def capabilities_list(self, *, deadline: float | None = None, **args: Unpack[sa.CapabilitiesListArgs]) -> list[sm.CapabilityRow]:
        """Owner functions you may run on online machines: name, machine, risk, `state` (changed: waits for the owner)."""
        return await self._server("capabilities_list", dict(args), list[sm.CapabilityRow], deadline)

    async def capability_call(self, *, deadline: float | None = None, **args: Unpack[sa.CapabilityCallArgs]) -> Any:
        """Run a capability from capabilities_list by `name` with `args` (see capability_describe)."""
        return await self._server("capability_call", dict(args), Any, deadline)

    async def capability_describe(self, *, deadline: float | None = None, **args: Unpack[sa.CapabilityDescribeArgs]) -> sm.CapabilityDescribeOut:
        """A capability's input and output schemas and time limit."""
        return await self._server("capability_describe", dict(args), sm.CapabilityDescribeOut, deadline)

    async def capability_result(self, *, deadline: float | None = None, **args: Unpack[sa.CapabilityResultArgs]) -> Any:
        """The result of a capability that answered `running`, by its `call`. Ask again while it runs."""
        return await self._server("capability_result", dict(args), Any, deadline)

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
        """Past tasks, calls and agent sessions by machine, author, task, time and text. Call arguments: journal_search."""
        return await self._server("history_search", dict(args), sm.HistorySearchOut, deadline)

    async def machine_info(self, *, deadline: float | None = None, **args: Unpack[sa.MachineInfoArgs]) -> sm.MachineInfoOut:
        """One machine: its row and sys_info, offline too."""
        return await self._server("machine_info", dict(args), sm.MachineInfoOut, deadline)

    async def machines_list(self, *, deadline: float | None = None, **args: Unpack[sa.MachinesListArgs]) -> list[sm.MachineRow]:
        """The owner's machines: name, id, `state` (online, stale, paused, offline), `last_seen`, `activity`, `tools`, build, `behind`, `link`. Only online ones take calls."""
        return await self._server("machines_list", dict(args), list[sm.MachineRow], deadline)

    async def page_link(self, *, deadline: float | None = None, **args: Unpack[sa.PageLinkArgs]) -> sm.PageLinkOut:
        """Link to a Workspace page or record, for the user."""
        return await self._server("page_link", dict(args), sm.PageLinkOut, deadline)

    async def preview_open(self, *, deadline: float | None = None, **args: Unpack[sa.PreviewOpenArgs]) -> sm.PreviewOpenOut:
        """Open a name from previews_list in your own browser. Navigate to the returned URL. A private link signs you in as this agent for that preview. Keep it secret; open within 10 min."""
        return await self._server("preview_open", dict(args), sm.PreviewOpenOut, deadline)

    async def previews_list(self, *, deadline: float | None = None, **args: Unpack[sa.PreviewsListArgs]) -> list[sm.PreviewRow]:
        """Find previews on machines you can reach. Needs 'Open previews' (http). To test one, pass its name to preview_open."""
        return await self._server("previews_list", dict(args), list[sm.PreviewRow], deadline)

    async def showtime_guide(self, *, deadline: float | None = None, **args: Unpack[sa.ShowtimeGuideArgs]) -> str:
        """Call when the user asks to see what CMDOP can do (a demo or a show), or offer it to a user new to CMDOP: returns a guide for a short live demonstration on their machines."""
        return await self._server("showtime_guide", dict(args), str, deadline)

    async def tasks_list(self, *, deadline: float | None = None, **args: Unpack[sa.TasksListArgs]) -> sm.TasksListOut:
        """Running work by author: `tasks` started through cmdop, `outside` other processes per machine (agent:claude-code, agent:codex, user). Ended: history_search."""
        return await self._server("tasks_list", dict(args), sm.TasksListOut, deadline)

    async def capability(
        self, name: str, args: Mapping[str, Any] | None = None, *, machine: str | None = None, deadline: float | None = None
    ) -> Any:
        """Runs a function the owner of a machine declared and granted to this token; its answer as JSON, also when it takes minutes. `machine`: only when granted on more than one. `deadline`: how long to wait, ten minutes by default; past it, or when you stop waiting, the call is stopped. A function its owner declared `long` is a task without a time limit: past `deadline` it goes on, the answer says `running` with its `call`, and `capability_result` looks again."""
        call: dict[str, Any] = {"name": name, "args": dict(args or {})}
        if machine is not None:
            call["machine"] = machine
        return await self._form("capability_call", call, deadline)
