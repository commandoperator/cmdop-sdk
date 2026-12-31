// Generated from cmdop/crates/tools/tools.schema.json (sha256 87494f6d6f734a2c, cmdop 0.1.87) by exports/sdk/gen/gen.ts. Do not edit.

//! Every argument and result of every tool.
//!
//! Structs and word lists grow: a new server may add to them, so they are `non_exhaustive`, and a word that this
//! version does not know arrives as `Unrecognized`.

use serde::{Deserialize, Serialize};

/// No arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccessGetArgs {}

impl Default for AccessGetArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl AccessGetArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {}
    }
}

/// The calling agent's own access.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccessGetOut {
    /// Unix seconds when your access ends; null: when the owner ends it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<u64>,
    /// What you may do. `exec` includes `agent`.
    pub grants: Vec<String>,
    /// Your page in the owner's Workspace, where the owner changes your access.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// The machines you reach; null: every machine, also ones added later.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machines: Option<Vec<ReachedMachine>>,
    /// Your name, as the owner sees it.
    pub name: String,
    /// What the owner has not given you.
    pub not_granted: Vec<String>,
    pub note: String,
}

/// What `access_reduce` gives up.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccessReduceArgs {
    /// Classes to give up, as `access_get` names them in `grants`. Not `read`. Give at least one
    /// class or one machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grants: Option<Vec<String>>,
    /// Machines (name or id) to stop reaching. If you reach every machine, you then keep today's
    /// others and do not reach ones added later.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machines: Option<Vec<String>>,
}

impl Default for AccessReduceArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl AccessReduceArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            grants: None,
            machines: None,
        }
    }

    /// Classes to give up, as `access_get` names them in `grants`. Not `read`. Give at least one
    /// class or one machine.
    #[must_use]
    pub fn grants(mut self, grants: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.grants = Some(grants.into_iter().map(Into::into).collect());
        self
    }

    /// Machines (name or id) to stop reaching. If you reach every machine, you then keep today's
    /// others and do not reach ones added later.
    #[must_use]
    pub fn machines(mut self, machines: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.machines = Some(machines.into_iter().map(Into::into).collect());
        self
    }
}

/// The calling agent's own access.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AccessReduceOut {
    /// Unix seconds when your access ends; null: when the owner ends it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<u64>,
    /// What you may do. `exec` includes `agent`.
    pub grants: Vec<String>,
    /// Your page in the owner's Workspace, where the owner changes your access.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// The machines you reach; null: every machine, also ones added later.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machines: Option<Vec<ReachedMachine>>,
    /// Your name, as the owner sees it.
    pub name: String,
    /// What the owner has not given you.
    pub not_granted: Vec<String>,
    pub note: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Activity {
    /// Tool calls the server could read made to it since `since`; calls from a paired client,
    /// encrypted end to end, are not counted.
    pub calls: u64,
    /// Unix seconds.
    pub since: u64,
    /// Tasks started on the machine since `since`.
    pub tasks: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentCancelArgs {
    /// The `task` of an `agent_prompt` answer.
    pub task: u64,
}

impl AgentCancelArgs {
    /// With what it must have; the rest has setters.
    pub fn new(task: u64) -> Self {
        Self { task }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentCancelOut {
    /// The run was asked to stop; `task_output` shows when it has.
    pub stopping: bool,
    pub task: u64,
}

/// No arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentListArgs {}

impl Default for AgentListArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentListArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {}
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentListOut {
    /// The agents this machine's owner lets be prompted, in catalog order.
    pub agents: Vec<AgentRow>,
    /// The agent a prompt without `agent` goes to; absent when none is installed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentPromptArgs {
    /// Catalog id from `agent_list`. Absent: the machine's default agent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// Folder the agent works in. Absent: the agent's own folder on the machine, the same for
    /// every prompt, so a `session` continues there.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// What to ask, at most 16 KiB. The agent reads it as an instruction.
    pub prompt: String,
    /// The session to continue: its id from an earlier answer or `agent_sessions`, or what a person
    /// calls it (its name, branch, group or a word of its title). A name that matches more than one
    /// answers `ambiguous` with the candidates and runs nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    /// Ask for less than the machine allows; never more.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tier: Option<Tier>,
    /// Seconds to wait for the answer (default 50, at most 240). A run still going then keeps
    /// going: follow it with `task_output` on `task`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_secs: Option<u32>,
}

impl AgentPromptArgs {
    /// With what it must have; the rest has setters.
    pub fn new(prompt: impl Into<String>) -> Self {
        Self {
            agent: None,
            cwd: None,
            prompt: prompt.into(),
            session: None,
            tier: None,
            wait_secs: None,
        }
    }

    /// Catalog id from `agent_list`. Absent: the machine's default agent.
    #[must_use]
    pub fn agent(mut self, agent: impl Into<String>) -> Self {
        self.agent = Some(agent.into());
        self
    }

    /// Folder the agent works in. Absent: the agent's own folder on the machine, the same for
    /// every prompt, so a `session` continues there.
    #[must_use]
    pub fn cwd(mut self, cwd: impl Into<String>) -> Self {
        self.cwd = Some(cwd.into());
        self
    }

    /// The session to continue: its id from an earlier answer or `agent_sessions`, or what a person
    /// calls it (its name, branch, group or a word of its title). A name that matches more than one
    /// answers `ambiguous` with the candidates and runs nothing.
    #[must_use]
    pub fn session(mut self, session: impl Into<String>) -> Self {
        self.session = Some(session.into());
        self
    }

    /// Ask for less than the machine allows; never more.
    #[must_use]
    pub fn tier(mut self, tier: Tier) -> Self {
        self.tier = Some(tier);
        self
    }

    /// Seconds to wait for the answer (default 50, at most 240). A run still going then keeps
    /// going: follow it with `task_output` on `task`.
    #[must_use]
    pub fn wait_secs(mut self, wait_secs: u32) -> Self {
        self.wait_secs = Some(wait_secs);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentPromptOut {
    /// The agent that answered.
    pub agent: String,
    /// Why there is no answer, when `state` is `failed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    /// The page of `task` in the owner's Workspace, for the user; the server adds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// Something about the run that the user should know.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    /// The kind of failure, when the agent's own output names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reason: Option<FailReason>,
    /// Pass it back as `session` to continue.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    pub state: RunState,
    /// The run's task: `task_output` reads it, `agent_cancel` stops it.
    pub task: u64,
    /// The agent's final answer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// The tier the run had.
    pub tier: Tier,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentRow {
    /// A run of it is going on; another prompt answers `busy` until it ends.
    pub busy: bool,
    /// Catalog id: pass it as `agent`.
    pub id: String,
    /// Its program is installed on this machine.
    pub installed: bool,
    /// The product name.
    pub name: String,
    pub protocol: Protocol,
    /// A run can be continued by passing back its `session`.
    pub resume: bool,
    /// Its sign-in as the last run of it showed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sign_in: Option<SignIn>,
    /// The most a prompt to it may do here.
    pub tier: Tier,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSession {
    pub agent: String,
    /// The person archived it in the agent's own list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub archived: Option<bool>,
    /// The git branch it worked on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub branch: Option<String>,
    /// The folder it ran in, when known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// The project or section the agent's own list puts it in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    /// The name the person gave it, at most 80 characters. This, `title`, `group` and `branch` are
    /// the person's own text: present only for a caller with the `agent` class.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Where it was started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<Program>,
    /// Pass it as `session` to `agent_prompt`.
    pub session: String,
    /// The title the agent made for it, at most 80 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// Last activity, unix seconds.
    pub updated: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSessionsArgs {
    /// Catalog id. Absent: every agent `agent_list` shows.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub agent: Option<String>,
    /// Only the sessions a person would mean by this: the id, else the exact name, else the
    /// branch, else the group, else a word of the name or title (the first that matches any).
    /// Needs the `agent` class, like the names it reads.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub find: Option<String>,
    /// At most this many, newest first (default 20, at most 200).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
}

impl Default for AgentSessionsArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl AgentSessionsArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            agent: None,
            find: None,
            limit: None,
        }
    }

    /// Catalog id. Absent: every agent `agent_list` shows.
    #[must_use]
    pub fn agent(mut self, agent: impl Into<String>) -> Self {
        self.agent = Some(agent.into());
        self
    }

    /// Only the sessions a person would mean by this: the id, else the exact name, else the
    /// branch, else the group, else a word of the name or title (the first that matches any).
    /// Needs the `agent` class, like the names it reads.
    #[must_use]
    pub fn find(mut self, find: impl Into<String>) -> Self {
        self.find = Some(find.into());
        self
    }

    /// At most this many, newest first (default 20, at most 200).
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AgentSessionsOut {
    pub sessions: Vec<AgentSession>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppOpenArgs {
    /// App name or bundle id. Must be allowed for `control`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
    /// Do not bring it to the front (default true).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub background: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observe: Option<Observe>,
    /// A file or folder to open (with `app`, in that app).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl Default for AppOpenArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl AppOpenArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            app: None,
            background: None,
            observe: None,
            path: None,
        }
    }

    /// App name or bundle id. Must be allowed for `control`.
    #[must_use]
    pub fn app(mut self, app: impl Into<String>) -> Self {
        self.app = Some(app.into());
        self
    }

    /// Do not bring it to the front (default true).
    #[must_use]
    pub fn background(mut self, background: bool) -> Self {
        self.background = Some(background);
        self
    }

    /// Sets `observe`.
    #[must_use]
    pub fn observe(mut self, observe: Observe) -> Self {
        self.observe = Some(observe);
        self
    }

    /// A file or folder to open (with `app`, in that app).
    #[must_use]
    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }
}

/// What every input tool answers. `dispatched` means the event reached the OS, not that the app
/// did what the agent hoped: look (`observe`, or a capture) to know.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct AppOpenOut {
    /// Id of the audit line on the machine.
    pub audit_id: String,
    pub dispatched: bool,
    /// The frontmost app or window changed because of the action.
    pub foreground_changed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation: Option<Observation>,
    /// How long the screen took to go quiet after the action, in milliseconds.
    pub settled_ms: u64,
}

/// Which part of CMDOP it is about.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Area {
    /// Installing or updating CMDOP on a computer.
    #[serde(rename = "install")]
    Install,
    /// Connecting an agent or a computer, signing in, tokens and permissions.
    #[serde(rename = "connect")]
    Connect,
    /// A tool's behaviour, arguments or result.
    #[serde(rename = "tools")]
    Tools,
    /// Files: reading, writing, uploading, sharing.
    #[serde(rename = "files")]
    Files,
    /// Previews of apps running on a computer.
    #[serde(rename = "previews")]
    Previews,
    /// The desktop app.
    #[serde(rename = "window")]
    Window,
    /// The owner's web page.
    #[serde(rename = "page")]
    Page,
    /// The SDK.
    #[serde(rename = "sdk")]
    Sdk,
    /// docs.cmdop.ai.
    #[serde(rename = "docs")]
    Docs,
    /// Plans and billing.
    #[serde(rename = "billing")]
    Billing,
    /// Anything else about CMDOP.
    #[serde(rename = "other")]
    Other,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Area {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Install => "install",
            Self::Connect => "connect",
            Self::Tools => "tools",
            Self::Files => "files",
            Self::Previews => "previews",
            Self::Window => "window",
            Self::Page => "page",
            Self::Sdk => "sdk",
            Self::Docs => "docs",
            Self::Billing => "billing",
            Self::Other => "other",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Area {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Button {
    #[serde(rename = "left")]
    Left,
    #[serde(rename = "right")]
    Right,
    #[serde(rename = "middle")]
    Middle,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Button {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Middle => "middle",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One call, as a caller sends it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CallRequest {
    /// The arguments, as the tool's input schema says. Absent means `{}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// How long the caller waits, in milliseconds. The call keeps the smaller of this and the
    /// tool's own time; past it the answer is `timed_out`. Absent: the tool's time.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deadline_ms: Option<u64>,
    /// Machine id or unique name; optional when exactly one machine is online.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// The arguments sealed for the machine, instead of `args`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sealed: Option<String>,
    /// The tool's name, in clear: the server routes and checks the grant by it.
    pub tool: String,
}

impl CallRequest {
    /// With what it must have; the rest has setters.
    pub fn new(tool: impl Into<String>) -> Self {
        Self {
            args: None,
            deadline_ms: None,
            machine: None,
            sealed: None,
            tool: tool.into(),
        }
    }

    /// The arguments, as the tool's input schema says. Absent means `{}`.
    #[must_use]
    pub fn args(mut self, args: serde_json::Value) -> Self {
        self.args = Some(args);
        self
    }

    /// How long the caller waits, in milliseconds. The call keeps the smaller of this and the
    /// tool's own time; past it the answer is `timed_out`. Absent: the tool's time.
    #[must_use]
    pub fn deadline_ms(mut self, deadline_ms: u64) -> Self {
        self.deadline_ms = Some(deadline_ms);
        self
    }

    /// Machine id or unique name; optional when exactly one machine is online.
    #[must_use]
    pub fn machine(mut self, machine: impl Into<String>) -> Self {
        self.machine = Some(machine.into());
        self
    }

    /// The arguments sealed for the machine, instead of `args`.
    #[must_use]
    pub fn sealed(mut self, sealed: impl Into<String>) -> Self {
        self.sealed = Some(sealed.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CallView {
    pub author: String,
    pub id: i64,
    pub machine: String,
    pub machine_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ms: Option<u64>,
    /// `ok`, an error code, `cancelled` (the caller went away first) or `interrupted` (the
    /// server stopped first); none while it runs.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outcome: Option<String>,
    /// The caller was refused (the grant, an OS permission or the app list said no), as opposed
    /// to the tool failing.
    pub refused: bool,
    /// Sealed end to end: the server never saw its arguments or answer. False for MCP
    /// and the page, whose calls pass through the server in clear.
    pub sealed: bool,
    pub started: u64,
    /// The task the call started (`task_start`) or named (a plain `task_output` / `task_stop`);
    /// none for other tools and for a sealed call that names a task.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<i64>,
    /// The token that made the call: an agent's id on `/api/agents`, or the owner's token.
    pub token: i64,
    pub tool: String,
}

/// `capabilities_list`'s arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CapabilitiesListArgs {
    /// Only this machine (name or id). Default: every machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
}

impl Default for CapabilitiesListArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl CapabilitiesListArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self { machine: None }
    }

    /// Only this machine (name or id). Default: every machine.
    #[must_use]
    pub fn machine(mut self, machine: impl Into<String>) -> Self {
        self.machine = Some(machine.into());
        self
    }
}

/// `capability_call`'s arguments: which capability, on which machine when the
/// caller holds it on more than one, and its own arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CapabilityCallArgs {
    /// The capability's own arguments, as `capability_describe` shows its input schema.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args: Option<serde_json::Value>,
    /// Machine name or id. Needed only when the capability is granted on more than one machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// The capability's name, as `capabilities_list` shows it.
    pub name: String,
    /// Seconds to wait for the result, 0 to 45. A call that takes longer answers `running` and
    /// goes on; `capability_result` gives its result. Default: 45 for an agent; a program that
    /// leaves it out waits to the end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_secs: Option<u64>,
}

impl CapabilityCallArgs {
    /// With what it must have; the rest has setters.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            args: None,
            machine: None,
            name: name.into(),
            wait_secs: None,
        }
    }

    /// The capability's own arguments, as `capability_describe` shows its input schema.
    #[must_use]
    pub fn args(mut self, args: serde_json::Value) -> Self {
        self.args = Some(args);
        self
    }

    /// Machine name or id. Needed only when the capability is granted on more than one machine.
    #[must_use]
    pub fn machine(mut self, machine: impl Into<String>) -> Self {
        self.machine = Some(machine.into());
        self
    }

    /// Seconds to wait for the result, 0 to 45. A call that takes longer answers `running` and
    /// goes on; `capability_result` gives its result. Default: 45 for an agent; a program that
    /// leaves it out waits to the end.
    #[must_use]
    pub fn wait_secs(mut self, wait_secs: u64) -> Self {
        self.wait_secs = Some(wait_secs);
        self
    }
}

/// `capability_describe`'s arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CapabilityDescribeArgs {
    /// Machine name or id. Needed only when the capability is granted on more than one machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// The capability's name, as `capabilities_list` shows it.
    pub name: String,
}

impl CapabilityDescribeArgs {
    /// With what it must have; the rest has setters.
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            machine: None,
            name: name.into(),
        }
    }

    /// Machine name or id. Needed only when the capability is granted on more than one machine.
    #[must_use]
    pub fn machine(mut self, machine: impl Into<String>) -> Self {
        self.machine = Some(machine.into());
        self
    }
}

/// One capability with its schemas, as `capability_describe` shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CapabilityDescribeOut {
    pub description: String,
    /// JSON schema of its arguments.
    pub input: serde_json::Value,
    /// It runs as a task without a time limit: the call answers `running`, and
    /// `capability_result` how it ended. Absent: it does not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub long: Option<bool>,
    /// The machine's name.
    pub machine: String,
    pub machine_id: String,
    pub name: String,
    /// JSON schema of its result; null for one that answers `{stdout, stderr, exit_code}`, or, when
    /// `long`, `{state, task, exit_code, signal, text}`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub output: Option<serde_json::Value>,
    /// The risk its owner declared: a label, not a gate.
    pub risk: String,
    /// `ready`: it runs. `changed`: its definition is not the one granted, or it changed on the
    /// machine; the owner has to confirm it before it runs again.
    pub state: String,
    pub timeout_secs: u64,
    /// A short line for a person; absent when its owner gave none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// `capability_result`'s arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CapabilityResultArgs {
    /// The `call` of the answer that said `running`.
    pub call: String,
    /// Stop the call instead of waiting for it. For programs: no agent is offered it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<bool>,
    /// Seconds to wait for the end, 0 to 45 (default 45; more counts as 45).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_secs: Option<u64>,
}

impl CapabilityResultArgs {
    /// With what it must have; the rest has setters.
    pub fn new(call: impl Into<String>) -> Self {
        Self {
            call: call.into(),
            stop: None,
            wait_secs: None,
        }
    }

    /// Stop the call instead of waiting for it. For programs: no agent is offered it.
    #[must_use]
    pub fn stop(mut self, stop: bool) -> Self {
        self.stop = Some(stop);
        self
    }

    /// Seconds to wait for the end, 0 to 45 (default 45; more counts as 45).
    #[must_use]
    pub fn wait_secs(mut self, wait_secs: u64) -> Self {
        self.wait_secs = Some(wait_secs);
        self
    }
}

/// One capability the caller holds, as `capabilities_list` shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CapabilityRow {
    pub description: String,
    /// The machine's name.
    pub machine: String,
    pub machine_id: String,
    pub name: String,
    /// The risk its owner declared: a label, not a gate.
    pub risk: String,
    /// `ready`: it runs. `changed`: its definition is not the one granted, or it changed on the
    /// machine; the owner has to confirm it before it runs again.
    pub state: String,
    /// A short line for a person; absent when its owner gave none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
}

/// Why a link is `fair` or `poor`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Cause {
    /// The server is far and the link does what it always does: nothing is wrong and nothing can
    /// be done. Said only of a steady link that loses nothing.
    #[serde(rename = "far")]
    Far,
    /// The round trip varies.
    #[serde(rename = "uneven")]
    Uneven,
    /// Pings get no answer.
    #[serde(rename = "losing")]
    Losing,
    /// Slower than this link has shown it can be.
    #[serde(rename = "slow_now")]
    SlowNow,
    /// A word a newer machine added; shown as nothing.
    #[serde(rename = "unknown")]
    Unknown,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Cause {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Far => "far",
            Self::Uneven => "uneven",
            Self::Losing => "losing",
            Self::SlowNow => "slow_now",
            Self::Unknown => "unknown",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Cause {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CgroupCpuObservation {
    pub interval_usec: u64,
    pub period_usec: u64,
    pub quota_usec: u64,
    pub usage_usec_delta: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CgroupMemoryObservation {
    /// Remaining charge headroom under the observed limits, not free/reclaimable RAM.
    pub headroom_bytes: u64,
    pub limit_bytes: u64,
}

/// The runtime a container machine runs under.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ContainerRuntime {
    #[serde(rename = "docker")]
    Docker,
    #[serde(rename = "podman")]
    Podman,
    /// LXC or LXD (also `lxc-libvirt`).
    #[serde(rename = "lxc")]
    Lxc,
    /// A Kubernetes pod, whatever runs its containers underneath.
    #[serde(rename = "kubernetes")]
    Kubernetes,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl ContainerRuntime {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Docker => "docker",
            Self::Podman => "podman",
            Self::Lxc => "lxc",
            Self::Kubernetes => "kubernetes",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for ContainerRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// No arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ControlReleaseArgs {}

impl Default for ControlReleaseArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl ControlReleaseArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {}
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ControlReleaseOut {
    /// A lease was held and is given back.
    pub released: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct CpuObservation {
    /// Monotonic elapsed time between the two successful reads, in milliseconds.
    pub interval_ms: u64,
    /// Rounded 0–100 percentage spent executing, excluding idle, I/O wait and steal.
    pub percent: u8,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Disk {
    pub available: u64,
    pub mount: String,
    pub total: u64,
}

/// What removing an item costs.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum DiskClass {
    /// Rebuilt by the agent itself.
    #[serde(rename = "cache")]
    Cache,
    /// Rebuilt by a command, at a cost.
    #[serde(rename = "regenerable")]
    Regenerable,
    /// Costs resume, history or rewind: only old files count, the newest are kept.
    #[serde(rename = "feature")]
    Feature,
    /// Kept: measured only.
    #[serde(rename = "user-data")]
    UserData,
    /// Credentials: kept, measured only.
    #[serde(rename = "secret")]
    Secret,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl DiskClass {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Cache => "cache",
            Self::Regenerable => "regenerable",
            Self::Feature => "feature",
            Self::UserData => "user-data",
            Self::Secret => "secret",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for DiskClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DiskCleanArgs {
    /// Say what would be removed and remove nothing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dry_run: Option<bool>,
    /// Remove only files unchanged for at least this many days. It can only raise an item's own
    /// age.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub older_than_days: Option<u32>,
    /// As in `disk_usage`: `agent:<id>`, `cache:<id>` or `worktrees:<id>`. Absent: every one known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<String>>,
}

impl Default for DiskCleanArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl DiskCleanArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            dry_run: None,
            older_than_days: None,
            targets: None,
        }
    }

    /// Say what would be removed and remove nothing.
    #[must_use]
    pub fn dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = Some(dry_run);
        self
    }

    /// Remove only files unchanged for at least this many days. It can only raise an item's own
    /// age.
    #[must_use]
    pub fn older_than_days(mut self, older_than_days: u32) -> Self {
        self.older_than_days = Some(older_than_days);
        self
    }

    /// As in `disk_usage`: `agent:<id>`, `cache:<id>` or `worktrees:<id>`. Absent: every one known.
    #[must_use]
    pub fn targets(mut self, targets: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.targets = Some(targets.into_iter().map(Into::into).collect());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DiskCleanOut {
    pub dry_run: bool,
    /// Bytes removed, or that would be on a dry run.
    pub freed_bytes: u64,
    pub targets: Vec<DiskCleaned>,
    /// The walk stopped at its limit: run it again to go further.
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DiskCleaned {
    /// Files removed: caches deleted, sessions moved to the Trash, the files of removed worktrees.
    pub files: u64,
    pub freed_bytes: u64,
    /// Why the whole target was left, when it was: its program is running, or the open files
    /// could not be checked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<String>,
    /// Files left because they changed since the count, a program holds them open, or they could
    /// not be removed; a worktree git refused to remove counts as one.
    pub skipped: u64,
    /// `agent:<id>`, `cache:<id>` or `worktrees:<id>`.
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DiskItem {
    /// Bytes on disk (blocks, a hard-linked file once).
    pub bytes: u64,
    pub class: DiskClass,
    /// What a clean would free: old enough, not among the newest kept, not protected; 0
    /// for `user-data` and `secret`. Links are not followed and other volumes are not entered.
    pub cleanable_bytes: u64,
    pub cleanable_files: u64,
    pub files: u64,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DiskTarget {
    pub bytes: u64,
    pub cleanable_bytes: u64,
    /// The items found on this machine; one that does not exist is left out.
    pub items: Vec<DiskItem>,
    /// The agent's or the tool's name.
    pub label: String,
    /// `agent:<id>`, `cache:<id>` or `worktrees:<id>`.
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DiskUsageArgs {
    /// Count only files unchanged for at least this many days. It can only raise an item's own
    /// age.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub older_than_days: Option<u32>,
    /// `agent:<id>` for one agent's own files (`agent:claude-code`), `cache:<id>` for a developer
    /// cache no agent owns (`cache:cargo`, `cache:npm`, `cache:pnpm`), `worktrees:<id>` for the git
    /// worktrees an agent left in its projects (`worktrees:claude-code`). Absent: every one known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub targets: Option<Vec<String>>,
}

impl Default for DiskUsageArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl DiskUsageArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            older_than_days: None,
            targets: None,
        }
    }

    /// Count only files unchanged for at least this many days. It can only raise an item's own
    /// age.
    #[must_use]
    pub fn older_than_days(mut self, older_than_days: u32) -> Self {
        self.older_than_days = Some(older_than_days);
        self
    }

    /// `agent:<id>` for one agent's own files (`agent:claude-code`), `cache:<id>` for a developer
    /// cache no agent owns (`cache:cargo`, `cache:npm`, `cache:pnpm`), `worktrees:<id>` for the git
    /// worktrees an agent left in its projects (`worktrees:claude-code`). Absent: every one known.
    #[must_use]
    pub fn targets(mut self, targets: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.targets = Some(targets.into_iter().map(Into::into).collect());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DiskUsageOut {
    /// Bytes on disk of every item measured.
    pub bytes: u64,
    /// Of those, what a clean would free.
    pub cleanable_bytes: u64,
    pub targets: Vec<DiskTarget>,
    /// The walk stopped at its limit of files or time: the numbers are a lower bound.
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DisplayInfo {
    pub height: u32,
    pub id: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    pub primary: bool,
    /// Physical pixels per point (2.0 on a Retina display).
    pub scale: f64,
    /// Size in screen points.
    pub width: u32,
    pub x: i32,
    pub y: i32,
}

/// A run of the owner's agent dock on that machine (persistent context S4), from the app's
/// `dock.log`: start, stop and exit only, never keystrokes or output.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DockRunView {
    /// Unix milliseconds; absent while it runs, or when the app quit first (`exit` is `lost`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<u64>,
    /// The exit code, `signal`, or `lost`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit: Option<String>,
    /// Unix milliseconds.
    pub started: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DocsReadArgs {
    /// The page: `guides/connect`, `/guides/connect`, its docs.cmdop.ai address or the `.md`
    /// link a page carries. Absent: the contents, every page with its path and title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl Default for DocsReadArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl DocsReadArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self { path: None }
    }

    /// The page: `guides/connect`, `/guides/connect`, its docs.cmdop.ai address or the `.md`
    /// link a page carries. Absent: the contents, every page with its path and title.
    #[must_use]
    pub fn path(mut self, path: impl Into<String>) -> Self {
        self.path = Some(path.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Encoding {
    #[serde(rename = "utf8")]
    Utf8,
    #[serde(rename = "base64")]
    Base64,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Encoding {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Utf8 => "utf8",
            Self::Base64 => "base64",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Encoding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Entry {
    pub kind: EntryKind,
    /// Unix seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<u64>,
    pub name: String,
    /// Bytes; 0 for folders.
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum EntryKind {
    #[serde(rename = "file")]
    File,
    #[serde(rename = "dir")]
    Dir,
    #[serde(rename = "symlink")]
    Symlink,
    #[serde(rename = "other")]
    Other,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl EntryKind {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::File => "file",
            Self::Dir => "dir",
            Self::Symlink => "symlink",
            Self::Other => "other",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for EntryKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ErrorCode {
    #[serde(rename = "other")]
    Other,
    /// The grant or the machine's ceiling does not allow it.
    #[serde(rename = "denied")]
    Denied,
    /// This machine does not have the tool: its program is older, or a screen tool has no screen
    /// there. A tool the machine's own limit leaves out is `denied` instead.
    #[serde(rename = "unknown_tool")]
    UnknownTool,
    /// The arguments do not match the tool's schema.
    #[serde(rename = "bad_args")]
    BadArgs,
    /// The path or the thing named does not exist.
    #[serde(rename = "not_found")]
    NotFound,
    /// The computer cannot accept this call right now.
    #[serde(rename = "busy")]
    Busy,
    /// The OS has not granted screen capture or input to the machine program.
    #[serde(rename = "permission_missing")]
    PermissionMissing,
    /// The screen is locked or asleep.
    #[serde(rename = "screen_locked")]
    ScreenLocked,
    /// A pixel action without a current capture of that display, or the display changed.
    #[serde(rename = "stale_capture")]
    StaleCapture,
    /// The element id is not in the tree any more.
    #[serde(rename = "element_gone")]
    ElementGone,
    /// `control` is not allowed for this app on this machine.
    #[serde(rename = "app_not_allowed")]
    AppNotAllowed,
    /// The owner paused control, or the lease was ended.
    #[serde(rename = "lease_paused")]
    LeasePaused,
    /// The owner stopped agents on this machine: no tool runs until a person resumes it there.
    /// With `details.stopped_by` the call was running, and a part of it may have happened. Do not
    /// look for another way and do not ask to resume; tell the person.
    #[serde(rename = "paused")]
    Paused,
    /// The machine is not connected: it is off or asleep, or cmdop is not running on it, or its
    /// link ended before it answered (then the call may have run there). Only its owner can
    /// bring it back; do not retry until `machines_list` shows it online. Sent by the server,
    /// never by a machine.
    #[serde(rename = "offline")]
    Offline,
    /// Too many calls: the machine's screen input this minute, or the workspace's tool calls this
    /// minute under its plan (then `details.plan`, `details.per_minute` and
    /// `details.retry_after_s`). Wait, then try again.
    #[serde(rename = "rate_limited")]
    RateLimited,
    /// The workspace's plan allows no more of this: `details.resource` (`computers`),
    /// `details.used`, `details.allowed`, `details.plan`. Retrying does not help; the owner removes
    /// one or changes the plan. Sent by the server, never by a machine.
    #[serde(rename = "quota_exceeded")]
    QuotaExceeded,
    /// The event may not have reached the OS; it is never replayed.
    #[serde(rename = "not_dispatched")]
    NotDispatched,
    /// The display left (unplugged or resized) between capture and action.
    #[serde(rename = "display_gone")]
    DisplayGone,
    /// No answer within the call's deadline: the caller's, or the tool's own time if shorter.
    #[serde(rename = "timed_out")]
    TimedOut,
    /// The caller stopped the call before it answered. The machine was told to stop it; what it
    /// had done by then stays done.
    #[serde(rename = "cancelled")]
    Cancelled,
    /// Arguments, a result, a file or a chunk exceed the operation's size limit. One message
    /// between server and machine remains capped at 16 MiB; upload files and chunks have their
    /// own bounds. Oversized data is refused; any earlier confirmed upload progress remains.
    #[serde(rename = "too_large")]
    TooLarge,
    /// `fs_write` would replace an existing file and no `expect_sha256` came with it: get its
    /// SHA-256 with `fs_stat` and `hash=true` and pass it. Nothing was written.
    #[serde(rename = "hash_required")]
    HashRequired,
    /// The tool ran and failed.
    #[serde(rename = "failed")]
    Failed,
    /// The change raises what agents may do; only a person present at the machine can allow it.
    #[serde(rename = "needs_presence")]
    NeedsPresence,
    /// No live token of this workspace came with the call, or its kind may not use this door.
    /// `details.reason` says which: `unknown`, `revoked`, `expired` with `expired_at` (unix
    /// seconds), or `second_factor` (an owner token while the owner's second factor is on: use an
    /// agent token). Do not retry: an expired token works again only once the owner extends it.
    /// Sent by the server, never by a machine.
    #[serde(rename = "unauthorized")]
    Unauthorized,
    /// The agent program tried something its run may not do (a tool on a text-only run, a step
    /// the sandbox denied), so the run was stopped. What it said until then is in the result.
    #[serde(rename = "tool_refused")]
    ToolRefused,
    /// This machine cannot fence the agent program as its tier needs (no sandbox for this
    /// system, or the kernel is too old), so nothing was started.
    #[serde(rename = "sandbox_unavailable")]
    SandboxUnavailable,
    /// The capability is not what its owner approved on the machine, or not the version the
    /// grant was given for: the owner approves it again there.
    #[serde(rename = "capability_changed")]
    CapabilityChanged,
    /// A name the call gave matches more than one thing (an `agent_prompt` `session` given by its
    /// name, branch, group or title), so nothing ran. `details.candidates` lists up to five, newest
    /// first; call again with one's `session` id.
    #[serde(rename = "ambiguous")]
    Ambiguous,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl ErrorCode {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Other => "other",
            Self::Denied => "denied",
            Self::UnknownTool => "unknown_tool",
            Self::BadArgs => "bad_args",
            Self::NotFound => "not_found",
            Self::Busy => "busy",
            Self::PermissionMissing => "permission_missing",
            Self::ScreenLocked => "screen_locked",
            Self::StaleCapture => "stale_capture",
            Self::ElementGone => "element_gone",
            Self::AppNotAllowed => "app_not_allowed",
            Self::LeasePaused => "lease_paused",
            Self::Paused => "paused",
            Self::Offline => "offline",
            Self::RateLimited => "rate_limited",
            Self::QuotaExceeded => "quota_exceeded",
            Self::NotDispatched => "not_dispatched",
            Self::DisplayGone => "display_gone",
            Self::TimedOut => "timed_out",
            Self::Cancelled => "cancelled",
            Self::TooLarge => "too_large",
            Self::HashRequired => "hash_required",
            Self::Failed => "failed",
            Self::NeedsPresence => "needs_presence",
            Self::Unauthorized => "unauthorized",
            Self::ToolRefused => "tool_refused",
            Self::SandboxUnavailable => "sandbox_unavailable",
            Self::CapabilityChanged => "capability_changed",
            Self::Ambiguous => "ambiguous",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExecRunArgs {
    /// Program and arguments, run directly without a shell. Give this or `command`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub argv: Option<Vec<String>>,
    /// A shell command line, run as `/bin/sh -c <command>`. Give this or `argv`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Working folder. Default: the user's home folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// Extra environment variables for this command. It gets these and a small base (PATH, HOME,
    /// USER, SHELL, the locale, the desktop session); nothing else of cmdop's own environment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env: Option<std::collections::BTreeMap<String, String>>,
    /// Text written to the command's standard input, then closed. Default: no input.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stdin: Option<String>,
    /// Seconds before the command and its whole process group are stopped (default 120, at most
    /// 600). Long work goes to `task_start`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_secs: Option<u64>,
    /// Answer after this many seconds even if the command still runs: it then goes on as a task
    /// (`running`, `task`), still bounded by `timeout_secs`. Default: wait for its end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_secs: Option<u64>,
}

impl Default for ExecRunArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl ExecRunArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            argv: None,
            command: None,
            cwd: None,
            env: None,
            stdin: None,
            timeout_secs: None,
            wait_secs: None,
        }
    }

    /// Program and arguments, run directly without a shell. Give this or `command`.
    #[must_use]
    pub fn argv(mut self, argv: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.argv = Some(argv.into_iter().map(Into::into).collect());
        self
    }

    /// A shell command line, run as `/bin/sh -c <command>`. Give this or `argv`.
    #[must_use]
    pub fn command(mut self, command: impl Into<String>) -> Self {
        self.command = Some(command.into());
        self
    }

    /// Working folder. Default: the user's home folder.
    #[must_use]
    pub fn cwd(mut self, cwd: impl Into<String>) -> Self {
        self.cwd = Some(cwd.into());
        self
    }

    /// Extra environment variables for this command. It gets these and a small base (PATH, HOME,
    /// USER, SHELL, the locale, the desktop session); nothing else of cmdop's own environment.
    #[must_use]
    pub fn env(mut self, env: std::collections::BTreeMap<String, String>) -> Self {
        self.env = Some(env);
        self
    }

    /// Text written to the command's standard input, then closed. Default: no input.
    #[must_use]
    pub fn stdin(mut self, stdin: impl Into<String>) -> Self {
        self.stdin = Some(stdin.into());
        self
    }

    /// Seconds before the command and its whole process group are stopped (default 120, at most
    /// 600). Long work goes to `task_start`.
    #[must_use]
    pub fn timeout_secs(mut self, timeout_secs: u64) -> Self {
        self.timeout_secs = Some(timeout_secs);
        self
    }

    /// Answer after this many seconds even if the command still runs: it then goes on as a task
    /// (`running`, `task`), still bounded by `timeout_secs`. Default: wait for its end.
    #[must_use]
    pub fn wait_secs(mut self, wait_secs: u64) -> Self {
        self.wait_secs = Some(wait_secs);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ExecRunOut {
    /// Stopped because the call was cancelled.
    pub cancelled: bool,
    pub duration_ms: u64,
    /// Exit code; absent when the command was ended by a signal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    /// The page of `task` in the owner's Workspace, for the user; the server adds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    /// macOS refused the command for a missing permission. Absent when that is not certain.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission_missing: Option<PermissionMissing>,
    /// Still running after `wait_secs`: it goes on as `task`; `task_output` reads the rest and,
    /// once it has ended, its exit code. Absent when the command has ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub running: Option<bool>,
    /// The signal that ended it (Unix).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<i32>,
    /// The end of standard error, at most 64 KiB.
    pub stderr: String,
    /// When stderr was longer than 64 KiB: a file on the machine with all of it (up to 100 MiB),
    /// readable with `fs_read`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stderr_file: Option<String>,
    /// The end of standard output, at most 64 KiB, as text (invalid UTF-8 replaced).
    pub stdout: String,
    /// When stdout was longer than 64 KiB: a file on the machine with all of it (up to 100 MiB),
    /// readable with `fs_read`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stdout_file: Option<String>,
    /// The task it goes on as, when `running`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<u64>,
    /// Stopped because it ran longer than `timeout_secs`.
    pub timed_out: bool,
    /// Not all output is here. Either it was longer, and the whole of it is in the files below, or
    /// something the command started still held it open 4 s after the command ended.
    pub truncated: bool,
}

/// Why a `failed` run has no answer, when the agent program said so in a field of its own
/// output rather than only in words.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum FailReason {
    /// The agent program is not signed in on the machine, or its sign-in expired and it could
    /// not renew it. Retrying does not help: its owner signs it in on that machine.
    #[serde(rename = "signed_out")]
    SignedOut,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl FailReason {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::SignedOut => "signed_out",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for FailReason {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// `feedback_send`'s arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FeedbackSendArgs {
    pub area: Area,
    /// At most 4000 characters, in CMDOP's terms: what you tried (tool, arguments in words),
    /// what happened (the error code and message), what you expected or would find easier. No
    /// tokens, keys, passwords, personal data or file contents: text that looks like a credential
    /// is refused.
    pub body: String,
    pub kind: Kind,
    /// The computer it happened on (id or unique name, as `machines_list` shows it): only its
    /// operating system is sent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// One line, at most 120 characters: what is wrong or what would be better.
    pub title: String,
    /// The CMDOP tool it is about, by name (`fs_share`), if one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
}

impl FeedbackSendArgs {
    /// With what it must have; the rest has setters.
    pub fn new(kind: Kind, area: Area, title: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            area,
            body: body.into(),
            kind,
            machine: None,
            title: title.into(),
            tool: None,
        }
    }

    /// The computer it happened on (id or unique name, as `machines_list` shows it): only its
    /// operating system is sent.
    #[must_use]
    pub fn machine(mut self, machine: impl Into<String>) -> Self {
        self.machine = Some(machine.into());
        self
    }

    /// The CMDOP tool it is about, by name (`fs_share`), if one.
    #[must_use]
    pub fn tool(mut self, tool: impl Into<String>) -> Self {
        self.tool = Some(tool.into());
        self
    }
}

/// `feedback_send`'s result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FeedbackSendOut {
    /// The report's id at CMDOP; a repeat answers the id of the report it repeats.
    pub id: String,
    /// True: the same report came in the last 7 days and was counted on it.
    pub repeat: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsDeleteArgs {
    /// File or folder on the machine. Absolute, or relative to the user's home folder. The home
    /// folder, the file system root and the machine's allowed roots themselves are refused.
    pub path: String,
    /// Remove for good instead of moving to the trash (macOS ~/.Trash, Linux the freedesktop
    /// trash). Only where the trash cannot take it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permanent: Option<bool>,
    /// Allow a folder that is not empty.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recursive: Option<bool>,
}

impl FsDeleteArgs {
    /// With what it must have; the rest has setters.
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            path: path.into(),
            permanent: None,
            recursive: None,
        }
    }

    /// Remove for good instead of moving to the trash (macOS ~/.Trash, Linux the freedesktop
    /// trash). Only where the trash cannot take it.
    #[must_use]
    pub fn permanent(mut self, permanent: bool) -> Self {
        self.permanent = Some(permanent);
        self
    }

    /// Allow a folder that is not empty.
    #[must_use]
    pub fn recursive(mut self, recursive: bool) -> Self {
        self.recursive = Some(recursive);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsDeleteOut {
    pub path: String,
    /// Where it went in the trash; absent when removed for good.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trashed_to: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsEditArgs {
    /// Refuse unless the file's SHA-256 is this: from `fs_stat` with hash=true, or the sha256 the
    /// last write of it returned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect_sha256: Option<String>,
    /// What replaces it.
    pub new: String,
    /// The exact text to replace, whitespace included; no regular expressions, no fuzzy matching.
    /// Must occur once, unless `replace_all`.
    pub old: String,
    /// Text file on the machine. Absolute, or relative to the user's home folder.
    pub path: String,
    /// Replace every occurrence instead of exactly one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub replace_all: Option<bool>,
}

impl FsEditArgs {
    /// With what it must have; the rest has setters.
    pub fn new(path: impl Into<String>, old: impl Into<String>, new: impl Into<String>) -> Self {
        Self {
            expect_sha256: None,
            new: new.into(),
            old: old.into(),
            path: path.into(),
            replace_all: None,
        }
    }

    /// Refuse unless the file's SHA-256 is this: from `fs_stat` with hash=true, or the sha256 the
    /// last write of it returned.
    #[must_use]
    pub fn expect_sha256(mut self, expect_sha256: impl Into<String>) -> Self {
        self.expect_sha256 = Some(expect_sha256.into());
        self
    }

    /// Replace every occurrence instead of exactly one.
    #[must_use]
    pub fn replace_all(mut self, replace_all: bool) -> Self {
        self.replace_all = Some(replace_all);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsEditOut {
    pub path: String,
    /// Occurrences replaced.
    pub replaced: u64,
    /// SHA-256 of the new content.
    pub sha256: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsListArgs {
    /// Include names starting with a dot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// At most this many entries (default 500, at most 5000), sorted by name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Folder on the machine. Absolute, or relative to the user's home folder; `~` is the home.
    pub path: String,
}

impl FsListArgs {
    /// With what it must have; the rest has setters.
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            hidden: None,
            limit: None,
            path: path.into(),
        }
    }

    /// Include names starting with a dot.
    #[must_use]
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = Some(hidden);
        self
    }

    /// At most this many entries (default 500, at most 5000), sorted by name.
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsListOut {
    pub entries: Vec<Entry>,
    /// The folder, resolved to an absolute path.
    pub path: String,
    /// More entries exist than were returned.
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsReadArgs {
    /// Read at most this many bytes (default 262144, at most 4194304).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_bytes: Option<u64>,
    /// Start at this byte (default 0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub offset: Option<u64>,
    /// File on the machine. Absolute, or relative to the user's home folder; `~` is the home.
    pub path: String,
}

impl FsReadArgs {
    /// With what it must have; the rest has setters.
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            max_bytes: None,
            offset: None,
            path: path.into(),
        }
    }

    /// Read at most this many bytes (default 262144, at most 4194304).
    #[must_use]
    pub fn max_bytes(mut self, max_bytes: u64) -> Self {
        self.max_bytes = Some(max_bytes);
        self
    }

    /// Start at this byte (default 0).
    #[must_use]
    pub fn offset(mut self, offset: u64) -> Self {
        self.offset = Some(offset);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsReadOut {
    pub data: String,
    /// `utf8` when `data` is the text itself, `base64` when the bytes are not valid UTF-8.
    pub encoding: Encoding,
    /// With `truncated`: the `offset` that reads on, with no gap and no repeat. Absent from an older
    /// machine.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_offset: Option<u64>,
    pub offset: u64,
    /// The file, resolved to an absolute path.
    pub path: String,
    /// The file's whole size in bytes.
    pub size: u64,
    /// The file goes on after what was returned; read on from `next_offset`.
    pub truncated: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsSearchArgs {
    /// Text to find inside files (plain text, not a regular expression). Files over 4 MiB and
    /// files that are not text are skipped. Default: match by name only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    /// Also enter and match names starting with a dot.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    /// Compare `name` and `content` ignoring letter case.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ignore_case: Option<bool>,
    /// At most this many matches (default 200, at most 2000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Folder levels below `root` to enter (default 12, at most 64).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_depth: Option<u32>,
    /// File name pattern with `*` and `?`, matched against the name only, for example `*.rs`.
    /// Default: every name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Folder to search under. Absolute, or relative to the user's home folder. Symlinks are not
    /// followed; folders holding keys and credentials are skipped.
    pub root: String,
}

impl FsSearchArgs {
    /// With what it must have; the rest has setters.
    pub fn new(root: impl Into<String>) -> Self {
        Self {
            content: None,
            hidden: None,
            ignore_case: None,
            limit: None,
            max_depth: None,
            name: None,
            root: root.into(),
        }
    }

    /// Text to find inside files (plain text, not a regular expression). Files over 4 MiB and
    /// files that are not text are skipped. Default: match by name only.
    #[must_use]
    pub fn content(mut self, content: impl Into<String>) -> Self {
        self.content = Some(content.into());
        self
    }

    /// Also enter and match names starting with a dot.
    #[must_use]
    pub fn hidden(mut self, hidden: bool) -> Self {
        self.hidden = Some(hidden);
        self
    }

    /// Compare `name` and `content` ignoring letter case.
    #[must_use]
    pub fn ignore_case(mut self, ignore_case: bool) -> Self {
        self.ignore_case = Some(ignore_case);
        self
    }

    /// At most this many matches (default 200, at most 2000).
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Folder levels below `root` to enter (default 12, at most 64).
    #[must_use]
    pub fn max_depth(mut self, max_depth: u32) -> Self {
        self.max_depth = Some(max_depth);
        self
    }

    /// File name pattern with `*` and `?`, matched against the name only, for example `*.rs`.
    /// Default: every name.
    #[must_use]
    pub fn name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsSearchOut {
    pub matches: Vec<SearchMatch>,
    /// The root, resolved to an absolute path.
    pub root: String,
    /// Files looked at.
    pub scanned: u64,
    /// Stopped early: the limit, the time cap (20 s) or the file count cap was reached.
    pub truncated: bool,
}

/// `fs_share`'s arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsShareArgs {
    /// How long the link works: `1h`, `1d` (default) or `7d`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<Lifetime>,
    /// The computer: its id or unique name, as `machines_list` shows it.
    pub machine: String,
    /// The file's absolute path on that computer. Folders are refused.
    pub path: String,
}

impl FsShareArgs {
    /// With what it must have; the rest has setters.
    pub fn new(machine: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            expires: None,
            machine: machine.into(),
            path: path.into(),
        }
    }

    /// How long the link works: `1h`, `1d` (default) or `7d`.
    #[must_use]
    pub fn expires(mut self, expires: Lifetime) -> Self {
        self.expires = Some(expires);
        self
    }
}

/// `fs_share`'s result.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsShareOut {
    /// When the link stops working, unix seconds.
    pub expires_at: u64,
    /// The file's name.
    pub name: String,
    /// Bytes.
    pub size: u64,
    /// The media type the link serves.
    #[serde(rename = "type")]
    pub r#type: String,
    /// The link. It opens the file in the user's browser, signed in to their CMDOP page; give it
    /// to them as it is.
    pub url: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsStatArgs {
    /// Also return the file's SHA-256: up to 64 MiB on program 0.1.16,
    /// or 256 MiB from program 0.1.18. Pass it as `expect_sha256` to
    /// `fs_write` or `fs_edit` to refuse a write when the file changed in between.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hash: Option<bool>,
    /// File or folder on the machine. Absolute, or relative to the user's home folder.
    pub path: String,
}

impl FsStatArgs {
    /// With what it must have; the rest has setters.
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            hash: None,
            path: path.into(),
        }
    }

    /// Also return the file's SHA-256: up to 64 MiB on program 0.1.16,
    /// or 256 MiB from program 0.1.18. Pass it as `expect_sha256` to
    /// `fs_write` or `fs_edit` to refuse a write when the file changed in between.
    #[must_use]
    pub fn hash(mut self, hash: bool) -> Self {
        self.hash = Some(hash);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsStatOut {
    /// Unix seconds, where the file system keeps it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created: Option<u64>,
    pub kind: EntryKind,
    /// When `path` itself is a symlink: where it points.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link_target: Option<String>,
    /// Permission bits in octal, for example `644`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    /// Unix seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modified: Option<u64>,
    /// Resolved absolute path (symlinks followed).
    pub path: String,
    /// Lower-case hex when `hash` was asked: files up to 64 MiB on program 0.1.16,
    /// or 256 MiB from program 0.1.18.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sha256: Option<String>,
    /// Bytes; 0 for folders.
    pub size: u64,
    /// Whether the user the machine program runs as may write it.
    pub writable: bool,
}

/// Stop an unfinished upload and remove only its owned temporary data.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsUploadAbortArgs {
    /// The id bound by `fs_upload_begin`, owned by this same authenticated caller.
    pub transfer: String,
}

impl FsUploadAbortArgs {
    /// With what it must have; the rest has setters.
    pub fn new(transfer: impl Into<String>) -> Self {
        Self {
            transfer: transfer.into(),
        }
    }
}

/// Progress or a terminal receipt, without file bytes or source credentials.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsUploadAbortOut {
    /// Maximum decoded bytes in a chunk.
    pub chunk_max_bytes: u64,
    /// Fixed expiry as Unix seconds.
    pub expires_at: u64,
    /// Seconds until `expires_at`, beside `needs_secs`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_secs: Option<u64>,
    /// About how many seconds the rest takes at the speed this connection has shown. When it is more
    /// than `expires_in_secs`, the upload will not finish: stop it and send less. Absent while the
    /// speed is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_secs: Option<u64>,
    /// Durable confirmed byte offset. Only continue from this value.
    pub offset: u64,
    /// Bound canonical absolute destination.
    pub path: String,
    /// Present only after verified publication.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt: Option<FsWriteOut>,
    /// Expected whole-file SHA-256; a committed receipt confirms verification.
    pub sha256: String,
    /// Expected whole-file decoded bytes.
    pub size: u64,
    /// Current durable state.
    pub state: UploadState,
    /// Client-generated upload id.
    pub transfer: String,
}

/// Reserve a new destination and bind the expected content to this caller.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsUploadBeginArgs {
    /// Create missing parent folders. Default: false.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mkdirs: Option<bool>,
    /// Destination on the machine. Existing files are never replaced.
    pub path: String,
    /// Expected whole-file SHA-256: 64 lowercase hexadecimal characters.
    pub sha256: String,
    /// Exact decoded byte count, at most 268435456 (256 MiB).
    pub size: u64,
    /// Client-generated id: 32 lowercase hexadecimal characters. Reuse only for this upload.
    pub transfer: String,
}

impl FsUploadBeginArgs {
    /// With what it must have; the rest has setters.
    pub fn new(
        transfer: impl Into<String>,
        path: impl Into<String>,
        size: u64,
        sha256: impl Into<String>,
    ) -> Self {
        Self {
            mkdirs: None,
            path: path.into(),
            sha256: sha256.into(),
            size,
            transfer: transfer.into(),
        }
    }

    /// Create missing parent folders. Default: false.
    #[must_use]
    pub fn mkdirs(mut self, mkdirs: bool) -> Self {
        self.mkdirs = Some(mkdirs);
        self
    }
}

/// Progress or a terminal receipt, without file bytes or source credentials.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsUploadBeginOut {
    /// Maximum decoded bytes in a chunk.
    pub chunk_max_bytes: u64,
    /// Fixed expiry as Unix seconds.
    pub expires_at: u64,
    /// Seconds until `expires_at`, beside `needs_secs`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_secs: Option<u64>,
    /// About how many seconds the rest takes at the speed this connection has shown. When it is more
    /// than `expires_in_secs`, the upload will not finish: stop it and send less. Absent while the
    /// speed is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_secs: Option<u64>,
    /// Durable confirmed byte offset. Only continue from this value.
    pub offset: u64,
    /// Bound canonical absolute destination.
    pub path: String,
    /// Present only after verified publication.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt: Option<FsWriteOut>,
    /// Expected whole-file SHA-256; a committed receipt confirms verification.
    pub sha256: String,
    /// Expected whole-file decoded bytes.
    pub size: u64,
    /// Current durable state.
    pub state: UploadState,
    /// Client-generated upload id.
    pub transfer: String,
}

/// Supply the next verified chunk, or reconcile an exact duplicate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsUploadChunkArgs {
    /// Base64-encoded bytes, at most 1048576 (1 MiB) decoded. Produce them in code, not by hand.
    pub data: String,
    /// Start at the receiver-confirmed decoded byte offset.
    pub offset: u64,
    /// SHA-256 of these decoded bytes: 64 lowercase hexadecimal characters.
    pub sha256: String,
    /// The id bound by `fs_upload_begin`, owned by this same authenticated caller.
    pub transfer: String,
}

impl FsUploadChunkArgs {
    /// With what it must have; the rest has setters.
    pub fn new(
        transfer: impl Into<String>,
        offset: u64,
        data: impl Into<String>,
        sha256: impl Into<String>,
    ) -> Self {
        Self {
            data: data.into(),
            offset,
            sha256: sha256.into(),
            transfer: transfer.into(),
        }
    }
}

/// Progress or a terminal receipt, without file bytes or source credentials.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsUploadChunkOut {
    /// Maximum decoded bytes in a chunk.
    pub chunk_max_bytes: u64,
    /// Fixed expiry as Unix seconds.
    pub expires_at: u64,
    /// Seconds until `expires_at`, beside `needs_secs`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_secs: Option<u64>,
    /// About how many seconds the rest takes at the speed this connection has shown. When it is more
    /// than `expires_in_secs`, the upload will not finish: stop it and send less. Absent while the
    /// speed is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_secs: Option<u64>,
    /// Durable confirmed byte offset. Only continue from this value.
    pub offset: u64,
    /// Bound canonical absolute destination.
    pub path: String,
    /// Present only after verified publication.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt: Option<FsWriteOut>,
    /// Expected whole-file SHA-256; a committed receipt confirms verification.
    pub sha256: String,
    /// Expected whole-file decoded bytes.
    pub size: u64,
    /// Current durable state.
    pub state: UploadState,
    /// Client-generated upload id.
    pub transfer: String,
}

/// Verify the complete file and publish it without replacing a destination.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsUploadCommitArgs {
    /// The id bound by `fs_upload_begin`, owned by this same authenticated caller.
    pub transfer: String,
}

impl FsUploadCommitArgs {
    /// With what it must have; the rest has setters.
    pub fn new(transfer: impl Into<String>) -> Self {
        Self {
            transfer: transfer.into(),
        }
    }
}

/// Progress or a terminal receipt, without file bytes or source credentials.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsUploadCommitOut {
    /// Maximum decoded bytes in a chunk.
    pub chunk_max_bytes: u64,
    /// Fixed expiry as Unix seconds.
    pub expires_at: u64,
    /// Seconds until `expires_at`, beside `needs_secs`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_secs: Option<u64>,
    /// About how many seconds the rest takes at the speed this connection has shown. When it is more
    /// than `expires_in_secs`, the upload will not finish: stop it and send less. Absent while the
    /// speed is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_secs: Option<u64>,
    /// Durable confirmed byte offset. Only continue from this value.
    pub offset: u64,
    /// Bound canonical absolute destination.
    pub path: String,
    /// Present only after verified publication.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt: Option<FsWriteOut>,
    /// Expected whole-file SHA-256; a committed receipt confirms verification.
    pub sha256: String,
    /// Expected whole-file decoded bytes.
    pub size: u64,
    /// Current durable state.
    pub state: UploadState,
    /// Client-generated upload id.
    pub transfer: String,
}

/// Inspect an owned upload's durable offset or terminal receipt.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsUploadStatusArgs {
    /// The id bound by `fs_upload_begin`, owned by this same authenticated caller.
    pub transfer: String,
}

impl FsUploadStatusArgs {
    /// With what it must have; the rest has setters.
    pub fn new(transfer: impl Into<String>) -> Self {
        Self {
            transfer: transfer.into(),
        }
    }
}

/// Progress or a terminal receipt, without file bytes or source credentials.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsUploadStatusOut {
    /// Maximum decoded bytes in a chunk.
    pub chunk_max_bytes: u64,
    /// Fixed expiry as Unix seconds.
    pub expires_at: u64,
    /// Seconds until `expires_at`, beside `needs_secs`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_in_secs: Option<u64>,
    /// About how many seconds the rest takes at the speed this connection has shown. When it is more
    /// than `expires_in_secs`, the upload will not finish: stop it and send less. Absent while the
    /// speed is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub needs_secs: Option<u64>,
    /// Durable confirmed byte offset. Only continue from this value.
    pub offset: u64,
    /// Bound canonical absolute destination.
    pub path: String,
    /// Present only after verified publication.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub receipt: Option<FsWriteOut>,
    /// Expected whole-file SHA-256; a committed receipt confirms verification.
    pub sha256: String,
    /// Expected whole-file decoded bytes.
    pub size: u64,
    /// Current durable state.
    pub state: UploadState,
    /// Client-generated upload id.
    pub transfer: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsWriteArgs {
    /// Refuse when the file already exists.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub create_only: Option<bool>,
    /// The whole new content.
    pub data: String,
    /// How `data` is written: `utf8` (default) or `base64`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub encoding: Option<Encoding>,
    /// The file's SHA-256 from `fs_stat` with hash=true, or as the last `fs_write` or `fs_edit` of it
    /// returned. Required to replace an existing file; the write is refused when the file changed since or does not exist.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expect_sha256: Option<String>,
    /// Create missing parent folders.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mkdirs: Option<bool>,
    /// File on the machine. Absolute, or relative to the user's home folder. An existing file
    /// keeps its permissions.
    pub path: String,
}

impl FsWriteArgs {
    /// With what it must have; the rest has setters.
    pub fn new(path: impl Into<String>, data: impl Into<String>) -> Self {
        Self {
            create_only: None,
            data: data.into(),
            encoding: None,
            expect_sha256: None,
            mkdirs: None,
            path: path.into(),
        }
    }

    /// Refuse when the file already exists.
    #[must_use]
    pub fn create_only(mut self, create_only: bool) -> Self {
        self.create_only = Some(create_only);
        self
    }

    /// How `data` is written: `utf8` (default) or `base64`.
    #[must_use]
    pub fn encoding(mut self, encoding: Encoding) -> Self {
        self.encoding = Some(encoding);
        self
    }

    /// The file's SHA-256 from `fs_stat` with hash=true, or as the last `fs_write` or `fs_edit` of it
    /// returned. Required to replace an existing file; the write is refused when the file changed since or does not exist.
    #[must_use]
    pub fn expect_sha256(mut self, expect_sha256: impl Into<String>) -> Self {
        self.expect_sha256 = Some(expect_sha256.into());
        self
    }

    /// Create missing parent folders.
    #[must_use]
    pub fn mkdirs(mut self, mkdirs: bool) -> Self {
        self.mkdirs = Some(mkdirs);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct FsWriteOut {
    /// The file did not exist before.
    pub created: bool,
    /// The file, as an absolute path.
    pub path: String,
    /// SHA-256 of the new content.
    pub sha256: String,
    /// Bytes written.
    pub size: u64,
}

/// How an image's pixels map to the screen. Coordinates an agent sends are pixels of the image
/// of the same `display`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Geometry {
    pub display: u32,
    pub image_h: u32,
    pub image_w: u32,
    /// The image's top-left corner, in screen points of the display.
    pub origin_x: i32,
    pub origin_y: i32,
    /// Screen points one image pixel covers (above 1 when the image was shrunk).
    pub scale: f64,
}

/// The link in one word. `measuring` until the machine has enough round trips to say.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Grade {
    #[serde(rename = "measuring")]
    Measuring,
    #[serde(rename = "good")]
    Good,
    #[serde(rename = "fair")]
    Fair,
    #[serde(rename = "poor")]
    Poor,
    /// A word a newer machine added, or none sent; shown as nothing.
    #[serde(rename = "unknown")]
    Unknown,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Grade {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Measuring => "measuring",
            Self::Good => "good",
            Self::Fair => "fair",
            Self::Poor => "poor",
            Self::Unknown => "unknown",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Grade {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What `history_search` returns.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum HistoryKind {
    /// Tasks started through cmdop: by whom, how they ended (code or signal).
    #[serde(rename = "tasks")]
    Tasks,
    /// Claude Code and Codex session files on the machines (author `agent:claude-code` or
    /// `agent:codex`); `kept` = cmdop holds a copy, `gone` = the vendor deleted its own.
    #[serde(rename = "sessions")]
    Sessions,
    /// Tool calls the server recorded: tool, author, outcome, time, the task; never arguments.
    #[serde(rename = "calls")]
    Calls,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl HistoryKind {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Tasks => "tasks",
            Self::Sessions => "sessions",
            Self::Calls => "calls",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for HistoryKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HistorySearchArgs {
    /// Author or its start: `owner`, `agent:` (every agent), `agent:<name>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// What to return. Default: tasks, sessions and calls.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<Vec<HistoryKind>>,
    /// At most this many of each kind, newest first (default 50, at most 200).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// Only this machine (name or id).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// Started (sessions: last changed) at or after this time, unix seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<u64>,
    /// Only this task (its row and the calls that started or named it; no sessions).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<i64>,
    /// Text, any case. Tasks: the command, the folder or the error (another author's only for an
    /// agent granted exec). Sessions: path, id, folder. Calls: the tool name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Started (sessions: last changed) before this time, unix seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<u64>,
}

impl Default for HistorySearchArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl HistorySearchArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            author: None,
            kind: None,
            limit: None,
            machine: None,
            since: None,
            task: None,
            text: None,
            until: None,
        }
    }

    /// Author or its start: `owner`, `agent:` (every agent), `agent:<name>`.
    #[must_use]
    pub fn author(mut self, author: impl Into<String>) -> Self {
        self.author = Some(author.into());
        self
    }

    /// What to return. Default: tasks, sessions and calls.
    #[must_use]
    pub fn kind(mut self, kind: impl IntoIterator<Item = HistoryKind>) -> Self {
        self.kind = Some(kind.into_iter().collect());
        self
    }

    /// At most this many of each kind, newest first (default 50, at most 200).
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// Only this machine (name or id).
    #[must_use]
    pub fn machine(mut self, machine: impl Into<String>) -> Self {
        self.machine = Some(machine.into());
        self
    }

    /// Started (sessions: last changed) at or after this time, unix seconds.
    #[must_use]
    pub fn since(mut self, since: u64) -> Self {
        self.since = Some(since);
        self
    }

    /// Only this task (its row and the calls that started or named it; no sessions).
    #[must_use]
    pub fn task(mut self, task: i64) -> Self {
        self.task = Some(task);
        self
    }

    /// Text, any case. Tasks: the command, the folder or the error (another author's only for an
    /// agent granted exec). Sessions: path, id, folder. Calls: the tool name.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Started (sessions: last changed) before this time, unix seconds.
    #[must_use]
    pub fn until(mut self, until: u64) -> Self {
        self.until = Some(until);
        self
    }
}

/// What `history_search` returns: each kind asked for, and only those.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct HistorySearchOut {
    /// Only calls the server could read: calls from a paired client, encrypted end to end, are
    /// left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calls: Option<Vec<CallView>>,
    /// Absent when `task` was given: a task has no sessions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sessions: Option<Vec<SessionView>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tasks: Option<Vec<ShownTask>>,
}

/// A picture. `data` is base64 of the encoded bytes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Image {
    /// Base64 of the encoded image.
    pub data: String,
    /// `png` (the only one now).
    pub format: String,
    pub height: u32,
    pub width: u32,
}

/// Which journal lines \[`JournalSearch`\] returns.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum JournalKind {
    /// A tool call the machine answered, refused ones included.
    #[serde(rename = "call")]
    Call,
    /// A task's start or end.
    #[serde(rename = "task")]
    Task,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl JournalKind {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Call => "call",
            Self::Task => "task",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for JournalKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct JournalSearchArgs {
    /// Author or its start: `owner`, `agent:` (every agent), `agent:<name>`. A task's lines match
    /// through the `task_start` call that began it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub author: Option<String>,
    /// Only calls or only task lines. Default: both.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<JournalKind>,
    /// At most this many lines, the newest (default 100, at most 500).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<u32>,
    /// At or after this time, unix seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub since: Option<u64>,
    /// Only the lines of this task (the server's task id).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub task: Option<u64>,
    /// Text, any case, in what this caller may see of a line: the tool, the outcome, the
    /// arguments, a task's command and folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    /// Only calls of this tool.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool: Option<String>,
    /// Before this time, unix seconds. The next older page: the oldest line's `t` / 1000, plus 1
    /// (lines of that second may repeat).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub until: Option<u64>,
}

impl Default for JournalSearchArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl JournalSearchArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            author: None,
            kind: None,
            limit: None,
            since: None,
            task: None,
            text: None,
            tool: None,
            until: None,
        }
    }

    /// Author or its start: `owner`, `agent:` (every agent), `agent:<name>`. A task's lines match
    /// through the `task_start` call that began it.
    #[must_use]
    pub fn author(mut self, author: impl Into<String>) -> Self {
        self.author = Some(author.into());
        self
    }

    /// Only calls or only task lines. Default: both.
    #[must_use]
    pub fn kind(mut self, kind: JournalKind) -> Self {
        self.kind = Some(kind);
        self
    }

    /// At most this many lines, the newest (default 100, at most 500).
    #[must_use]
    pub fn limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    /// At or after this time, unix seconds.
    #[must_use]
    pub fn since(mut self, since: u64) -> Self {
        self.since = Some(since);
        self
    }

    /// Only the lines of this task (the server's task id).
    #[must_use]
    pub fn task(mut self, task: u64) -> Self {
        self.task = Some(task);
        self
    }

    /// Text, any case, in what this caller may see of a line: the tool, the outcome, the
    /// arguments, a task's command and folder.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }

    /// Only calls of this tool.
    #[must_use]
    pub fn tool(mut self, tool: impl Into<String>) -> Self {
        self.tool = Some(tool.into());
        self
    }

    /// Before this time, unix seconds. The next older page: the oldest line's `t` / 1000, plus 1
    /// (lines of that second may repeat).
    #[must_use]
    pub fn until(mut self, until: u64) -> Self {
        self.until = Some(until);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct JournalSearchOut {
    /// Journal lines, oldest first; `t` is unix milliseconds. `call` lines: `tool`, `author`,
    /// `task`, `sealed`, `args` as the journal keeps them (paths, command lines and flags in clear,
    /// other values as length and hash), `outcome`, `ms`. `task` lines: `event` `start` (`pid`,
    /// `argv`, `cwd`) or `end` (`code`, `signal`), with the `author` of their `task_start` when it
    /// is still in the journal. `hidden` names what this caller may not see.
    pub events: Vec<serde_json::Value>,
    /// The answer stopped at its limit or size: older matching lines may exist.
    pub more: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KeyPressArgs {
    /// Hold the key this long, in ms (at most 5000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold_ms: Option<u64>,
    /// A key name: `a`, `Enter`, `Tab`, `Escape`, `ArrowDown`, `F5`, `Space`. One key; the
    /// modifiers go in `modifiers`, never as `"ctrl+s"`.
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modifiers: Option<Vec<Modifier>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observe: Option<Observe>,
    /// Press this many times (default 1, at most 100).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<u32>,
}

impl KeyPressArgs {
    /// With what it must have; the rest has setters.
    pub fn new(key: impl Into<String>) -> Self {
        Self {
            hold_ms: None,
            key: key.into(),
            modifiers: None,
            observe: None,
            repeat: None,
        }
    }

    /// Hold the key this long, in ms (at most 5000).
    #[must_use]
    pub fn hold_ms(mut self, hold_ms: u64) -> Self {
        self.hold_ms = Some(hold_ms);
        self
    }

    /// Sets `modifiers`.
    #[must_use]
    pub fn modifiers(mut self, modifiers: impl IntoIterator<Item = Modifier>) -> Self {
        self.modifiers = Some(modifiers.into_iter().collect());
        self
    }

    /// Sets `observe`.
    #[must_use]
    pub fn observe(mut self, observe: Observe) -> Self {
        self.observe = Some(observe);
        self
    }

    /// Press this many times (default 1, at most 100).
    #[must_use]
    pub fn repeat(mut self, repeat: u32) -> Self {
        self.repeat = Some(repeat);
        self
    }
}

/// What every input tool answers. `dispatched` means the event reached the OS, not that the app
/// did what the agent hoped: look (`observe`, or a capture) to know.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct KeyPressOut {
    /// Id of the audit line on the machine.
    pub audit_id: String,
    pub dispatched: bool,
    /// The frontmost app or window changed because of the action.
    pub foreground_changed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation: Option<Observation>,
    /// How long the screen took to go quiet after the action, in milliseconds.
    pub settled_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum KillSignal {
    #[serde(rename = "term")]
    Term,
    #[serde(rename = "int")]
    Int,
    #[serde(rename = "hup")]
    Hup,
    #[serde(rename = "kill")]
    Kill,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl KillSignal {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Term => "term",
            Self::Int => "int",
            Self::Hup => "hup",
            Self::Kill => "kill",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for KillSignal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// What the report is.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Kind {
    /// Something did not work as documented: an error, a wrong result, a hang.
    #[serde(rename = "problem")]
    Problem,
    /// It worked, but took more steps, retries or guessing than it should.
    #[serde(rename = "friction")]
    Friction,
    /// Something CMDOP could do, or do better.
    #[serde(rename = "idea")]
    Idea,
    /// The docs were wrong, missing or unclear.
    #[serde(rename = "docs")]
    Docs,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Kind {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Problem => "problem",
            Self::Friction => "friction",
            Self::Idea => "idea",
            Self::Docs => "docs",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Kind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A link's lifetime.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Lifetime {
    #[serde(rename = "1h")]
    OneHour,
    #[serde(rename = "1d")]
    OneDay,
    #[serde(rename = "7d")]
    SevenDays,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Lifetime {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::OneHour => "1h",
            Self::OneDay => "1d",
            Self::SevenDays => "7d",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Lifetime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The speed of the line one way.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinkRate {
    /// Unix seconds of the transfer that showed it.
    pub at: u64,
    /// The line was not the limit when this was seen: it does at least this.
    pub at_least: bool,
    /// Bits a second. A file of `size` bytes takes about `size * 11 / bits_per_s` seconds.
    pub bits_per_s: u64,
}

/// The speed of the line between a computer and its server, learned from transfers that happened
/// anyway. A side that is absent is not known.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinkSpeed {
    /// Toward the computer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub down: Option<LinkRate>,
    /// From the computer.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub up: Option<LinkRate>,
}

/// One measurement of a machine's link, as the server last received it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct LinkView {
    /// Unix seconds when the server received it.
    pub at: u64,
    /// Why, beside `fair` and `poor`: `far` (it is always this slow: nothing is wrong), `uneven`,
    /// `losing` (pings get no answer) or `slow_now` (slower than it can be). Left out when it is
    /// not known, and from an older program.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cause: Option<Cause>,
    /// The connection keeps breaking and comes back, whatever the numbers say; then the grade is
    /// `poor` with no cause. Left out otherwise.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropping: Option<bool>,
    /// `measuring`, `good`, `fair` or `poor`; the machine worsens it at once and improves it only
    /// after it held.
    pub grade: Grade,
    /// How much the round trip varies, milliseconds.
    pub jitter_ms: u32,
    /// Share of the machine's last 20 pings that got no answer in time, 0–100.
    pub loss_pct: u8,
    /// The fastest round trip since it connected, milliseconds: what the distance alone takes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_rtt_ms: Option<u32>,
    /// The smoothed round trip from the machine to this server and back, milliseconds.
    pub rtt_ms: u32,
    /// How fast the line between the computer and this server is, learned from files and previews
    /// that crossed it. Left out until one was large enough to show it: not known, not slow.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<LinkSpeed>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MachineInfoArgs {
    /// The computer: its name or id. Left out: the only one that is online.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
}

impl Default for MachineInfoArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl MachineInfoArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self { machine: None }
    }

    /// The computer: its name or id. Left out: the only one that is online.
    #[must_use]
    pub fn machine(mut self, machine: impl Into<String>) -> Self {
        self.machine = Some(machine.into());
        self
    }
}

/// What `machine_info` returns.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MachineInfoOut {
    /// `aarch64`, `x86_64`.
    pub arch: String,
    pub id: String,
    /// The internet address its link comes from: at home the router's, behind a VPN the VPN's, so it
    /// is not always one to connect to. Null when `missing.ip` says why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip: Option<String>,
    /// What kind of computer it is (`container`, `vm`, `laptop`, `desktop`, `server`); null when it
    /// did not say.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<MachineKind>,
    /// The name its owner gave it on the page; null when none, and `name` is `own_name`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Unix seconds of the last message from the machine.
    pub last_seen: u64,
    /// How good its link is; null while it is offline and when it was not measured lately.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<LinkView>,
    /// Why a part above is null.
    pub missing: Missing,
    /// What to call it: the name its owner gave it on the page, else the machine's own.
    pub name: String,
    /// `macos`, `linux`, `windows`.
    pub os: String,
    /// The name the machine gives itself.
    pub own_name: String,
    /// The country its link comes from; null while it is offline and when it is not known.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<Place>,
    /// The version of the cmdop program there.
    pub program: String,
    /// Whether it can take a call now: `online`, `stale`, `offline` or `paused`. Only `online`
    /// takes calls; for any other, tell the user instead of retrying.
    pub state: Presence,
    /// What the computer says of itself, as `sys_info` answers; null when `missing.system` says why.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<SysInfoOut>,
}

/// The kind of computer a machine runs on.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum MachineKind {
    #[serde(rename = "laptop")]
    Laptop,
    #[serde(rename = "desktop")]
    Desktop,
    /// A container: Docker, Podman, containerd, Kubernetes, LXC, systemd-nspawn.
    #[serde(rename = "container")]
    Container,
    /// A virtual machine or a cloud instance.
    #[serde(rename = "vm")]
    Vm,
    /// A server, or a board that names no chassis.
    #[serde(rename = "server")]
    Server,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl MachineKind {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Laptop => "laptop",
            Self::Desktop => "desktop",
            Self::Container => "container",
            Self::Vm => "vm",
            Self::Server => "server",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for MachineKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One row of `machines_list`: the machine as `/api/v1/machines` shows it, and its activity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MachineRow {
    /// The last 7 days' counts; absent when the server's store could not count them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity: Option<Activity>,
    pub arch: String,
    /// Whether a newer CMDOP release than `program` is published. Null when this server cannot
    /// say (it does not follow releases, as a self-hosted server may not) or `program` is not a
    /// release version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub behind: Option<bool>,
    /// The machine's key for sealed calls. A client trusts it only with `box_sig`, checked
    /// against the machine id it pinned.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub box_key: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub box_sig: Option<String>,
    /// The commit its program was built from (12 hex digits), as it said on its current or last
    /// link since the server started; null from an older program or before it dialled in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    /// What runs it when `kind` is `container` (`docker`, `podman`, `lxc`, `kubernetes`), as it
    /// said on its last link. Left out when it did not say: an older program, another kind, or it
    /// could not tell (containerd alone, systemd-nspawn).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub container_runtime: Option<ContainerRuntime>,
    /// Its program had changes not in `commit` (a developer's build). Not required in the
    /// document, so a client also reads a row from an older server, which sends none.
    pub dirty: bool,
    pub epoch: u64,
    pub id: String,
    /// What kind of computer it is (`container`, `vm`, `laptop`, `desktop`, `server`), as it said
    /// on its last link. Left out when it did not say: an older program, or it could not tell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<MachineKind>,
    /// The name its owner gave it on the page; null when none, and `name` is `own_name`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// Unix seconds of the last message from the machine.
    pub last_seen: u64,
    /// How good its link is, as the machine measured its keepalive round trips (machine presence
    /// P6). Left out while it is offline, before its first measurement on this link, when the last
    /// one is older than three minutes, and from a program that does not measure (before 0.1.32).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<LinkView>,
    /// What to call it: the name its owner gave it on the page, else the machine's own.
    pub name: String,
    /// The newest published CMDOP release this server knows, `0.1.10`; null when it knows none.
    /// The same on every row.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub newest_release: Option<String>,
    /// It has a live link (it may still be `stale` or `paused`; `state` says whether it can
    /// take a call).
    pub online: bool,
    pub os: String,
    /// The name the machine gives itself (`machine.json` `name`), from its last `Hello`.
    pub own_name: String,
    /// Whether its owner paused it (no tool runs there), as the machine reported on its live
    /// link; null while it is offline, or when its program is too old to report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paused: Option<bool>,
    /// Where the edge saw its live link (world map R2); null while offline or when the edge gave
    /// no country. Not required: an older server sends none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub place: Option<Place>,
    pub program: String,
    /// Unix seconds: when the current link came up, or when the machine was last seen.
    pub since: u64,
    /// Whether it can take a call now: `online`, `stale`, `offline` or `paused`. Only `online`
    /// takes calls; for any other, tell the user instead of retrying.
    pub state: Presence,
    /// How far that stop has come, as the machine checked it; null while it is not paused, and when
    /// it did not say (an older program, or a stop from before its start): then it is plain paused.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop: Option<StopState>,
    /// Tools the machine runs, as it announced them on its current or last link.
    pub tools: Vec<String>,
    /// Risk classes a call from the page or MCP may use on this machine: what its own ceiling
    /// allows, which no agent's grant can exceed. As the machine reported on its live link; null
    /// while it is offline, or when its program is too old to report.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unpaired_risks: Option<Vec<String>>,
}

/// No arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MachinesListArgs {}

impl Default for MachinesListArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl MachinesListArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {}
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct MemoryObservation {
    pub available_bytes: u64,
    pub total_bytes: u64,
}

/// Why a part of the answer is null. A part that is there has no word here.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Missing {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ip: Option<NoIp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system: Option<NoSystem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Modifier {
    #[serde(rename = "shift")]
    Shift,
    #[serde(rename = "ctrl")]
    Ctrl,
    #[serde(rename = "alt")]
    Alt,
    /// Command on macOS, the Windows key elsewhere.
    #[serde(rename = "meta")]
    Meta,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Modifier {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Shift => "shift",
            Self::Ctrl => "ctrl",
            Self::Alt => "alt",
            Self::Meta => "meta",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Modifier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why the address is not told.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum NoIp {
    /// Only a program that calls the SDK's door gets it, never an MCP client.
    #[serde(rename = "needs_sdk")]
    NeedsSdk,
    /// The token's access and the computer's own limit do not both allow `exec`.
    #[serde(rename = "needs_exec")]
    NeedsExec,
    /// The same for `network`.
    #[serde(rename = "needs_network")]
    NeedsNetwork,
    /// It is not connected, or stopped answering.
    #[serde(rename = "offline")]
    Offline,
    /// Its owner stopped agents there.
    #[serde(rename = "paused")]
    Paused,
    /// Its link did not come over the internet, or the server does not know from where.
    #[serde(rename = "not_seen")]
    NotSeen,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl NoIp {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::NeedsSdk => "needs_sdk",
            Self::NeedsExec => "needs_exec",
            Self::NeedsNetwork => "needs_network",
            Self::Offline => "offline",
            Self::Paused => "paused",
            Self::NotSeen => "not_seen",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for NoIp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why the computer did not say its part.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum NoSystem {
    /// It is not connected, or stopped answering.
    #[serde(rename = "offline")]
    Offline,
    /// Its owner stopped agents there.
    #[serde(rename = "paused")]
    Paused,
    /// The computer's own limit does not allow `read`.
    #[serde(rename = "denied")]
    Denied,
    /// It did not answer within five seconds.
    #[serde(rename = "timed_out")]
    TimedOut,
    /// It could not answer: its program is too old, busy, or failed.
    #[serde(rename = "failed")]
    Failed,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl NoSystem {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Offline => "offline",
            Self::Paused => "paused",
            Self::Denied => "denied",
            Self::TimedOut => "timed_out",
            Self::Failed => "failed",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for NoSystem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The state after an action, as asked with `observe`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Observation {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geometry: Option<Geometry>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<Image>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ui: Option<String>,
}

/// What an input call returns next to `dispatched`, when asked with `observe`.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Observe {
    /// Nothing more.
    #[serde(rename = "none")]
    None,
    /// The accessibility tree of the frontmost window, as `ui_snapshot` gives it.
    #[serde(rename = "ui")]
    Ui,
    /// A fresh screenshot of the display the action touched.
    #[serde(rename = "image")]
    Image,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Observe {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::None => "none",
            Self::Ui => "ui",
            Self::Image => "image",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Observe {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The operating systems with notes. Windows has none until it has a machine program (V4).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Os {
    #[serde(rename = "macos")]
    Macos,
    #[serde(rename = "linux")]
    Linux,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Os {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Macos => "macos",
            Self::Linux => "linux",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Os {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One piece of a running command's output, as a streaming `exec_run` sends it (the payload of
/// a `CallChunk`). The machine writes it and every client reads it, so it is defined here once.
/// Fields are in the order the text has always had them; `dropped` is absent when nothing was.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct OutputChunk {
    /// The output, as text (invalid UTF-8 replaced).
    pub data: String,
    /// Bytes left out just before this piece because the reader fell behind; the call's final
    /// result still has the whole tail.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dropped: Option<u64>,
    pub stream: OutputStream,
}

/// Which output of the command a piece comes from.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum OutputStream {
    #[serde(rename = "stdout")]
    Stdout,
    #[serde(rename = "stderr")]
    Stderr,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl OutputStream {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Stdout => "stdout",
            Self::Stderr => "stderr",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for OutputStream {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PageLinkArgs {
    /// One record in it, by the id other tools give: a task's, a preview's, a computer's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<String>,
    /// Only this computer's part of the page, by its id: for activity, previews and the like.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
    /// The page.
    pub page: String,
}

impl PageLinkArgs {
    /// With what it must have; the rest has setters.
    pub fn new(page: impl Into<String>) -> Self {
        Self {
            id: None,
            machine: None,
            page: page.into(),
        }
    }

    /// One record in it, by the id other tools give: a task's, a preview's, a computer's.
    #[must_use]
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// Only this computer's part of the page, by its id: for activity, previews and the like.
    #[must_use]
    pub fn machine(mut self, machine: impl Into<String>) -> Self {
        self.machine = Some(machine.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PageLinkOut {
    /// Give it to the user as it is; it opens when they are signed in.
    pub link: String,
}

/// A permission macOS refused a command for. Only a person at that computer can give it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PermissionMissing {
    /// Who needs it: `machine`, the program that runs commands (not the CMDOP app), or `starter`,
    /// the app that program was started from.
    pub holder: String,
    /// What to tell the person.
    pub human_action: String,
    /// `accessibility`, `automation`, `screen` or `full_disk`.
    pub permission: String,
    /// The file of `machine`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    /// Always true.
    pub requires_human: bool,
    /// `after_human`: not before the person has done it.
    pub retry: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Permissions {
    pub accessibility: String,
    /// `granted`, `denied`, `unknown` or `not_needed`.
    pub screen_capture: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonAskArgs {
    /// Only to wait on: the `ask` of an answer that said `waiting`, and nothing else with it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask: Option<String>,
    /// The answers to pick from, 2 to 4, shown as buttons in this order. Needs `question`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<PersonOption>>,
    /// A question. Needs `options`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub question: Option<String>,
    /// Your words: plain text, at most 300 characters and 4 lines together with `question`. Alone
    /// they are shown for 15 seconds.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

impl Default for PersonAskArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl PersonAskArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            ask: None,
            options: None,
            question: None,
            text: None,
        }
    }

    /// Only to wait on: the `ask` of an answer that said `waiting`, and nothing else with it.
    #[must_use]
    pub fn ask(mut self, ask: impl Into<String>) -> Self {
        self.ask = Some(ask.into());
        self
    }

    /// The answers to pick from, 2 to 4, shown as buttons in this order. Needs `question`.
    #[must_use]
    pub fn options(mut self, options: impl IntoIterator<Item = PersonOption>) -> Self {
        self.options = Some(options.into_iter().collect());
        self
    }

    /// A question. Needs `options`.
    #[must_use]
    pub fn question(mut self, question: impl Into<String>) -> Self {
        self.question = Some(question.into());
        self
    }

    /// Your words: plain text, at most 300 characters and 4 lines together with `question`. Alone
    /// they are shown for 15 seconds.
    #[must_use]
    pub fn text(mut self, text: impl Into<String>) -> Self {
        self.text = Some(text.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonAskOut {
    /// The `id` of the option picked; null unless `outcome` is `answered`. A choice on the screen
    /// about this question only: no permission for anything.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,
    /// While `waiting`: call again with this alone to wait on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ask: Option<String>,
    /// The words on that button.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// What happened and what to do, unless it is `answered` or `shown`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    pub outcome: PersonOutcome,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PersonOption {
    /// Returned as `answer` when the person picks it: 1 to 32 of `a-z`, `0-9`, `_`, `-`.
    pub id: String,
    /// The button's words, at most 24 characters.
    pub label: String,
}

impl PersonOption {
    /// With what it must have; the rest has setters.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
        }
    }
}

/// How it stands.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PersonOutcome {
    /// The person picked an option.
    #[serde(rename = "answered")]
    Answered,
    /// The person chose "Not now". Do not ask again at once.
    #[serde(rename = "closed")]
    Closed,
    /// Nobody answered within 5 minutes.
    #[serde(rename = "timeout")]
    Timeout,
    /// Words without a question are on the screen now.
    #[serde(rename = "shown")]
    Shown,
    /// The question is still on the screen: see `note`.
    #[serde(rename = "waiting")]
    Waiting,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl PersonOutcome {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Answered => "answered",
            Self::Closed => "closed",
            Self::Timeout => "timeout",
            Self::Shown => "shown",
            Self::Waiting => "waiting",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for PersonOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One machine's picture, or why there is none.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Picture {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub machine: String,
    pub machine_name: String,
    /// Processes of "the machine itself" (apps, daemons), only counted.
    pub others: u32,
    pub procs: Vec<ProcView>,
}

/// Where the edge saw a machine. Never "where you are": the edge's country and town of the address
/// it served, which a VPN or a relay moves.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Place {
    /// ISO 3166-1 alpha-2, as the edge gave it.
    pub country: String,
    /// Unix seconds.
    pub observed_at: u64,
    pub source: PlaceSource,
}

/// Who says where: `edge` (Cloudflare's `CF-IPCountry`), or `server`: the machine linked to the
/// server directly, past the edge, and has the place the server's operator set (`place` and
/// `city` in `server.toml`): "beside the server", not an observation of the machine.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PlaceSource {
    #[serde(rename = "edge")]
    Edge,
    #[serde(rename = "server")]
    Server,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl PlaceSource {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Edge => "edge",
            Self::Server => "server",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for PlaceSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A point in image pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    /// With what it must have; the rest has setters.
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

/// Where a pointer action lands: an element from `ui_snapshot`, or image pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PointerClickArgs {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub button: Option<Button>,
    /// 1 click, 2 double, 3 triple (default 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u8>,
    /// Display the pixel belongs to (default: the one last captured).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<u32>,
    /// An element id from the latest `ui_snapshot`. Preferred; a stale id is `element_gone`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<String>,
    /// Hold the button this long before release, in ms (at most 5000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hold_ms: Option<u64>,
    /// Keys held during the click.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modifiers: Option<Vec<Modifier>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observe: Option<Observe>,
    /// Image pixel, with `y`. Needs a `screen_capture` of the display first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<i32>,
}

impl Default for PointerClickArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl PointerClickArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            button: None,
            count: None,
            display: None,
            element: None,
            hold_ms: None,
            modifiers: None,
            observe: None,
            x: None,
            y: None,
        }
    }

    /// Sets `button`.
    #[must_use]
    pub fn button(mut self, button: Button) -> Self {
        self.button = Some(button);
        self
    }

    /// 1 click, 2 double, 3 triple (default 1).
    #[must_use]
    pub fn count(mut self, count: u8) -> Self {
        self.count = Some(count);
        self
    }

    /// Display the pixel belongs to (default: the one last captured).
    #[must_use]
    pub fn display(mut self, display: u32) -> Self {
        self.display = Some(display);
        self
    }

    /// An element id from the latest `ui_snapshot`. Preferred; a stale id is `element_gone`.
    #[must_use]
    pub fn element(mut self, element: impl Into<String>) -> Self {
        self.element = Some(element.into());
        self
    }

    /// Hold the button this long before release, in ms (at most 5000).
    #[must_use]
    pub fn hold_ms(mut self, hold_ms: u64) -> Self {
        self.hold_ms = Some(hold_ms);
        self
    }

    /// Keys held during the click.
    #[must_use]
    pub fn modifiers(mut self, modifiers: impl IntoIterator<Item = Modifier>) -> Self {
        self.modifiers = Some(modifiers.into_iter().collect());
        self
    }

    /// Sets `observe`.
    #[must_use]
    pub fn observe(mut self, observe: Observe) -> Self {
        self.observe = Some(observe);
        self
    }

    /// Image pixel, with `y`. Needs a `screen_capture` of the display first.
    #[must_use]
    pub fn x(mut self, x: i32) -> Self {
        self.x = Some(x);
        self
    }

    /// Sets `y`.
    #[must_use]
    pub fn y(mut self, y: i32) -> Self {
        self.y = Some(y);
        self
    }
}

/// What every input tool answers. `dispatched` means the event reached the OS, not that the app
/// did what the agent hoped: look (`observe`, or a capture) to know.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PointerClickOut {
    /// Id of the audit line on the machine.
    pub audit_id: String,
    pub dispatched: bool,
    /// The frontmost app or window changed because of the action.
    pub foreground_changed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation: Option<Observation>,
    /// How long the screen took to go quiet after the action, in milliseconds.
    pub settled_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PointerDragArgs {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub button: Option<Button>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<u32>,
    /// Total time of the drag (default 400, at most 10000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u64>,
    /// Or two elements: from and to.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_element: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub modifiers: Option<Vec<Modifier>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observe: Option<Observe>,
    /// Points to follow, in image pixels, at least two. The button goes down at the first and
    /// up at the last.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<Vec<Point>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_element: Option<String>,
}

impl Default for PointerDragArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl PointerDragArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            button: None,
            display: None,
            duration_ms: None,
            from_element: None,
            modifiers: None,
            observe: None,
            path: None,
            to_element: None,
        }
    }

    /// Sets `button`.
    #[must_use]
    pub fn button(mut self, button: Button) -> Self {
        self.button = Some(button);
        self
    }

    /// Sets `display`.
    #[must_use]
    pub fn display(mut self, display: u32) -> Self {
        self.display = Some(display);
        self
    }

    /// Total time of the drag (default 400, at most 10000).
    #[must_use]
    pub fn duration_ms(mut self, duration_ms: u64) -> Self {
        self.duration_ms = Some(duration_ms);
        self
    }

    /// Or two elements: from and to.
    #[must_use]
    pub fn from_element(mut self, from_element: impl Into<String>) -> Self {
        self.from_element = Some(from_element.into());
        self
    }

    /// Sets `modifiers`.
    #[must_use]
    pub fn modifiers(mut self, modifiers: impl IntoIterator<Item = Modifier>) -> Self {
        self.modifiers = Some(modifiers.into_iter().collect());
        self
    }

    /// Sets `observe`.
    #[must_use]
    pub fn observe(mut self, observe: Observe) -> Self {
        self.observe = Some(observe);
        self
    }

    /// Points to follow, in image pixels, at least two. The button goes down at the first and
    /// up at the last.
    #[must_use]
    pub fn path(mut self, path: impl IntoIterator<Item = Point>) -> Self {
        self.path = Some(path.into_iter().collect());
        self
    }

    /// Sets `to_element`.
    #[must_use]
    pub fn to_element(mut self, to_element: impl Into<String>) -> Self {
        self.to_element = Some(to_element.into());
        self
    }
}

/// What every input tool answers. `dispatched` means the event reached the OS, not that the app
/// did what the agent hoped: look (`observe`, or a capture) to know.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PointerDragOut {
    /// Id of the audit line on the machine.
    pub audit_id: String,
    pub dispatched: bool,
    /// The frontmost app or window changed because of the action.
    pub foreground_changed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation: Option<Observation>,
    /// How long the screen took to go quiet after the action, in milliseconds.
    pub settled_ms: u64,
}

/// Where a pointer action lands: an element from `ui_snapshot`, or image pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PointerMoveArgs {
    /// Display the pixel belongs to (default: the one last captured).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<u32>,
    /// An element id from the latest `ui_snapshot`. Preferred; a stale id is `element_gone`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observe: Option<Observe>,
    /// Image pixel, with `y`. Needs a `screen_capture` of the display first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<i32>,
}

impl Default for PointerMoveArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl PointerMoveArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            display: None,
            element: None,
            observe: None,
            x: None,
            y: None,
        }
    }

    /// Display the pixel belongs to (default: the one last captured).
    #[must_use]
    pub fn display(mut self, display: u32) -> Self {
        self.display = Some(display);
        self
    }

    /// An element id from the latest `ui_snapshot`. Preferred; a stale id is `element_gone`.
    #[must_use]
    pub fn element(mut self, element: impl Into<String>) -> Self {
        self.element = Some(element.into());
        self
    }

    /// Sets `observe`.
    #[must_use]
    pub fn observe(mut self, observe: Observe) -> Self {
        self.observe = Some(observe);
        self
    }

    /// Image pixel, with `y`. Needs a `screen_capture` of the display first.
    #[must_use]
    pub fn x(mut self, x: i32) -> Self {
        self.x = Some(x);
        self
    }

    /// Sets `y`.
    #[must_use]
    pub fn y(mut self, y: i32) -> Self {
        self.y = Some(y);
        self
    }
}

/// What every input tool answers. `dispatched` means the event reached the OS, not that the app
/// did what the agent hoped: look (`observe`, or a capture) to know.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PointerMoveOut {
    /// Id of the audit line on the machine.
    pub audit_id: String,
    pub dispatched: bool,
    /// The frontmost app or window changed because of the action.
    pub foreground_changed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation: Option<Observation>,
    /// How long the screen took to go quiet after the action, in milliseconds.
    pub settled_ms: u64,
}

/// Where a pointer action lands: an element from `ui_snapshot`, or image pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PointerScrollArgs {
    /// Display the pixel belongs to (default: the one last captured).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<u32>,
    /// Lines to the right (negative: left), -10..10.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dx: Option<i32>,
    /// Lines down (negative: up), -10..10.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dy: Option<i32>,
    /// An element id from the latest `ui_snapshot`. Preferred; a stale id is `element_gone`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub element: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observe: Option<Observe>,
    /// Image pixel, with `y`. Needs a `screen_capture` of the display first.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub x: Option<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub y: Option<i32>,
}

impl Default for PointerScrollArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl PointerScrollArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            display: None,
            dx: None,
            dy: None,
            element: None,
            observe: None,
            x: None,
            y: None,
        }
    }

    /// Display the pixel belongs to (default: the one last captured).
    #[must_use]
    pub fn display(mut self, display: u32) -> Self {
        self.display = Some(display);
        self
    }

    /// Lines to the right (negative: left), -10..10.
    #[must_use]
    pub fn dx(mut self, dx: i32) -> Self {
        self.dx = Some(dx);
        self
    }

    /// Lines down (negative: up), -10..10.
    #[must_use]
    pub fn dy(mut self, dy: i32) -> Self {
        self.dy = Some(dy);
        self
    }

    /// An element id from the latest `ui_snapshot`. Preferred; a stale id is `element_gone`.
    #[must_use]
    pub fn element(mut self, element: impl Into<String>) -> Self {
        self.element = Some(element.into());
        self
    }

    /// Sets `observe`.
    #[must_use]
    pub fn observe(mut self, observe: Observe) -> Self {
        self.observe = Some(observe);
        self
    }

    /// Image pixel, with `y`. Needs a `screen_capture` of the display first.
    #[must_use]
    pub fn x(mut self, x: i32) -> Self {
        self.x = Some(x);
        self
    }

    /// Sets `y`.
    #[must_use]
    pub fn y(mut self, y: i32) -> Self {
        self.y = Some(y);
        self
    }
}

/// What every input tool answers. `dispatched` means the event reached the OS, not that the app
/// did what the agent hoped: look (`observe`, or a capture) to know.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PointerScrollOut {
    /// Id of the audit line on the machine.
    pub audit_id: String,
    pub dispatched: bool,
    /// The frontmost app or window changed because of the action.
    pub foreground_changed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation: Option<Observation>,
    /// How long the screen took to go quiet after the action, in milliseconds.
    pub settled_ms: u64,
}

/// Whether a machine can take a call now, the one answer the page, the app, MCP, the SDK and the
/// refusals give (machine-presence V1). It is derived from the time of the machine's last
/// envelope, never from WebSocket control frames, so a proxy that pings cannot keep a gone
/// machine looking alive.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Presence {
    /// Linked and heard from within the stale limit: calls go through.
    #[serde(rename = "online")]
    Online,
    /// Linked, but nothing from it for longer than two of its pings: asleep, frozen or cut off.
    /// Calls are refused as `offline`; the link closes if it stays quiet.
    #[serde(rename = "stale")]
    Stale,
    /// No link: off, asleep, or cmdop is not running there.
    #[serde(rename = "offline")]
    Offline,
    /// Linked and paused by its owner: no tool runs until they resume it on the machine.
    #[serde(rename = "paused")]
    Paused,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Presence {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Online => "online",
            Self::Stale => "stale",
            Self::Offline => "offline",
            Self::Paused => "paused",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Presence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A preview's machine.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PreviewMachine {
    pub id: String,
    pub name: String,
    pub online: bool,
}

/// `preview_open`'s argument.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PreviewOpenArgs {
    /// The preview's name, as `previews_list` shows it.
    pub name: String,
}

impl PreviewOpenArgs {
    /// With what it must have; the rest has setters.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }
}

/// What `preview_open` returns (http-gate G5j).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PreviewOpenOut {
    /// Open this preview's sign-out confirmation in the same browser to end its agent session.
    /// This regular URL contains no credential. Absent for a public preview.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_session_url: Option<String>,
    /// Unix time when the private pass stops opening. Absent for a public preview.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<u64>,
    /// Navigate here in your own browser. A private pass signs this browser into this preview as
    /// the agent. It is secret and permits up to three opens within ten minutes.
    pub url: String,
}

/// One check of a preview's app, as the server saw it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PreviewResponse {
    /// When the server saw it, Unix seconds (for `checking` and `not_checked`: when it was asked).
    pub checked_at: u64,
    /// Not to be shown after this, Unix seconds; always later than `checked_at`. For `checking`
    /// and `not_checked`, when to ask again.
    pub expires_at: u64,
    pub outcome: ResponseOutcome,
    /// The app's HTTP status, for `answers` only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<u16>,
}

/// One preview with its share links, as the server tool `previews_list` gives it to an agent
/// (http-gate G5g): a link's note, expiry, state and browsers, never its address or code.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PreviewRow {
    /// Close works now: its machine is online with a program that closes on the owner's word.
    pub closable: bool,
    /// This server's path of its icon (`/api/v1/previews/{id}/icon`, \[`icon`\], P4), never the
    /// app's URL: present while its machine is online and no fresh "no icon" is known. The route
    /// may still answer 404.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub id: i64,
    /// The HTTP status of that answer: 500 or more is an app that answers and is broken. Kept in
    /// memory: none when it is not known, also after the server started.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_answer_status: Option<u16>,
    /// When its app last answered a check, Unix seconds, to within five minutes; the server checks
    /// the open previews of connected computers about every 20 minutes (\[`watch`\]). None when it
    /// was not seen to answer since the preview took its port. A computer that is off is not
    /// checked, so an old time alone does not say that the app is stopped: see `response`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_answered_at: Option<u64>,
    /// When the server last asked its app for an answer, whatever came back, Unix seconds; never
    /// before `last_answered_at`. A check that did not reach the app (its computer off, paused or
    /// busy) does not count. Kept in memory, except the time of an answer: none means not asked
    /// since the server started or since the preview took its port, not that the app is stopped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_checked_at: Option<u64>,
    /// The gate's last request to it, Unix seconds: exact since the server started, else the
    /// start of the last hour with a request in the past week; none when there was none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_request_at: Option<u64>,
    pub machine: PreviewMachine,
    pub name: String,
    /// Unix seconds.
    pub opened_at: u64,
    pub port: u16,
    /// The last check of whether its app answers (\[`response`\], P6), while fresh and over the
    /// machine's current link; none when unchecked, expired or the link changed since.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response: Option<PreviewResponse>,
    /// Its share links, newest first: the live ones and those that ended within a week.
    pub shares: Vec<ShareView>,
    /// Browsers signed in now (the owner's, guests' through links, agents').
    pub signed_in: u64,
    /// Of `signed_in`, the browsers signed in as an agent (http-gate G5j).
    pub signed_in_agents: u64,
    /// Where it comes from on its machine: `cmdop expose` or a container's label; none when the
    /// machine has not said (an older program, or not announced since the server started).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<PreviewSource>,
    /// The owner title, observed app title, declared name or host, in that order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// A custom title set by the owner, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_override: Option<String>,
    /// `https://<name>-<workspace>.<gate zone>`.
    pub url: String,
    pub visibility: Visibility,
}

/// Where a preview comes from on its machine (preview-duplicates D6).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum PreviewSource {
    /// `cmdop expose`, the window's switch or the page's Open.
    #[serde(rename = "expose")]
    Expose,
    /// A container's `cmdop.preview.name` label: close it by stopping the container.
    #[serde(rename = "label")]
    Label,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl PreviewSource {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Expose => "expose",
            Self::Label => "label",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for PreviewSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// No arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct PreviewsListArgs {}

impl Default for PreviewsListArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl PreviewsListArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {}
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Proc {
    /// Program and arguments, each cut to a sane length.
    pub argv: Vec<String>,
    /// `agent:claude-code`, `agent:codex`, or `user` (started from a shell, not by an agent).
    pub author: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    pub pid: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ppid: Option<u32>,
    /// Unix seconds.
    pub started: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProcKillArgs {
    pub pid: u32,
    /// `term` (default), `int`, `hup` or `kill`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<KillSignal>,
    /// Seconds to wait for the process to end (default 3, at most 30).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_secs: Option<u64>,
}

impl ProcKillArgs {
    /// With what it must have; the rest has setters.
    pub fn new(pid: u32) -> Self {
        Self {
            pid,
            signal: None,
            wait_secs: None,
        }
    }

    /// `term` (default), `int`, `hup` or `kill`.
    #[must_use]
    pub fn signal(mut self, signal: KillSignal) -> Self {
        self.signal = Some(signal);
        self
    }

    /// Seconds to wait for the process to end (default 3, at most 30).
    #[must_use]
    pub fn wait_secs(mut self, wait_secs: u64) -> Self {
        self.wait_secs = Some(wait_secs);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProcKillOut {
    /// The process was gone within `wait_secs`.
    pub exited: bool,
    pub pid: u32,
    pub signal: KillSignal,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProcListArgs {
    /// Only processes whose program name or command line contains this text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub filter: Option<String>,
}

impl Default for ProcListArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl ProcListArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self { filter: None }
    }

    /// Only processes whose program name or command line contains this text.
    #[must_use]
    pub fn filter(mut self, filter: impl Into<String>) -> Self {
        self.filter = Some(filter.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProcListOut {
    /// The user's other processes, not listed (system helpers, or over the list's cap).
    pub others: u32,
    pub procs: Vec<Proc>,
}

/// A process cmdop did not start, with who did.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ProcView {
    pub argv: Vec<String>,
    pub author: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    pub machine: String,
    pub machine_name: String,
    pub pid: u32,
    pub started: u64,
}

/// Where a session was started.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Program {
    /// The agent's command line, in a terminal.
    #[serde(rename = "cli")]
    Cli,
    /// The agent's desktop app or editor extension.
    #[serde(rename = "desktop")]
    Desktop,
    /// A headless run: a script, the SDK or `agent_prompt`.
    #[serde(rename = "exec")]
    Exec,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Program {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Cli => "cli",
            Self::Desktop => "desktop",
            Self::Exec => "exec",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Program {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How the machine talks to an agent program (the manifest's `bridge.protocol`).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Protocol {
    /// The prompt on standard input, an event stream of JSON lines back, with a session id.
    #[serde(rename = "headless_json")]
    HeadlessJson,
    /// The Agent Client Protocol. Not driven yet.
    #[serde(rename = "acp")]
    Acp,
    /// A terminal only: no events, sessions or resume. Not driven yet.
    #[serde(rename = "pty_only")]
    PtyOnly,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Protocol {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::HeadlessJson => "headless_json",
            Self::Acp => "acp",
            Self::PtyOnly => "pty_only",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Protocol {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ReachedMachine {
    pub id: String,
    pub name: String,
}

/// A rectangle in image pixels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Region {
    pub h: u32,
    pub w: u32,
    pub x: i32,
    pub y: i32,
}

impl Region {
    /// With what it must have; the rest has setters.
    pub fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Self { h, w, x, y }
    }
}

/// What a check found. Only `answers` says the app answered; only `app_stopped` says it did not.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ResponseOutcome {
    /// The app answered `HEAD /` through the gate, with `status`. Any status: a 404 or a 500 is an
    /// app that answers, not a healthy one.
    #[serde(rename = "answers")]
    Answers,
    /// The machine answered and nothing listens on the preview's port.
    #[serde(rename = "app_stopped")]
    AppStopped,
    /// No answer head within the check's 10 s: the app or the link is slow. Not a stopped app.
    #[serde(rename = "timeout")]
    Timeout,
    /// The app's answer broke a limit of the gate.
    #[serde(rename = "bad_answer")]
    BadAnswer,
    /// The machine has no live link that carries previews.
    #[serde(rename = "machine_offline")]
    MachineOffline,
    /// The machine's owner paused it.
    #[serde(rename = "machine_paused")]
    MachinePaused,
    /// The machine's link had no free place for the check.
    #[serde(rename = "busy")]
    Busy,
    /// The check did not finish (the link ended, the open failed, the machine dropped the name):
    /// nothing is known of the app.
    #[serde(rename = "unavailable")]
    Unavailable,
    /// A check of this preview is running now; ask again shortly.
    #[serde(rename = "checking")]
    Checking,
    /// Not checked: a bound of this server held (see the module doc); ask again after `expires_at`.
    #[serde(rename = "not_checked")]
    NotChecked,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl ResponseOutcome {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Answers => "answers",
            Self::AppStopped => "app_stopped",
            Self::Timeout => "timeout",
            Self::BadAnswer => "bad_answer",
            Self::MachineOffline => "machine_offline",
            Self::MachinePaused => "machine_paused",
            Self::Busy => "busy",
            Self::Unavailable => "unavailable",
            Self::Checking => "checking",
            Self::NotChecked => "not_checked",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for ResponseOutcome {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// How a run stands when `agent_prompt` returns.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum RunState {
    /// Still going after `wait_secs`.
    #[serde(rename = "running")]
    Running,
    /// Answered.
    #[serde(rename = "done")]
    Done,
    /// The program ended without an answer; `error` says why.
    #[serde(rename = "failed")]
    Failed,
    /// Stopped by `agent_cancel`, `task_stop` or the deadline.
    #[serde(rename = "stopped")]
    Stopped,
    /// The owner paused the machine.
    #[serde(rename = "paused")]
    Paused,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl RunState {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Stopped => "stopped",
            Self::Paused => "paused",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for RunState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ScreenCaptureArgs {
    /// Draw the cursor into the image.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<bool>,
    /// Display id from `screen_info` (default: the primary one).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<u32>,
    /// Longest side of the image in pixels (default 1280, at most 2000; a larger value is
    /// lowered to 2000, the most an agent client shows unscaled).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_edge: Option<u32>,
    /// Zoom: only this rectangle, in pixels of the latest capture of the display. The answer is
    /// not shrunk, so small text becomes readable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub region: Option<Region>,
    /// Capture one window (id from `window_list`) instead of the display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<u64>,
}

impl Default for ScreenCaptureArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl ScreenCaptureArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            cursor: None,
            display: None,
            max_edge: None,
            region: None,
            window: None,
        }
    }

    /// Draw the cursor into the image.
    #[must_use]
    pub fn cursor(mut self, cursor: bool) -> Self {
        self.cursor = Some(cursor);
        self
    }

    /// Display id from `screen_info` (default: the primary one).
    #[must_use]
    pub fn display(mut self, display: u32) -> Self {
        self.display = Some(display);
        self
    }

    /// Longest side of the image in pixels (default 1280, at most 2000; a larger value is
    /// lowered to 2000, the most an agent client shows unscaled).
    #[must_use]
    pub fn max_edge(mut self, max_edge: u32) -> Self {
        self.max_edge = Some(max_edge);
        self
    }

    /// Zoom: only this rectangle, in pixels of the latest capture of the display. The answer is
    /// not shrunk, so small text becomes readable.
    #[must_use]
    pub fn region(mut self, region: Region) -> Self {
        self.region = Some(region);
        self
    }

    /// Capture one window (id from `window_list`) instead of the display.
    #[must_use]
    pub fn window(mut self, window: u64) -> Self {
        self.window = Some(window);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ScreenCaptureOut {
    /// Id of the audit line (and of the saved copy) on the machine.
    pub audit_id: String,
    pub geometry: Geometry,
    pub image: Image,
}

/// No arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ScreenInfoArgs {}

impl Default for ScreenInfoArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl ScreenInfoArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {}
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ScreenInfoOut {
    /// Which backend runs here: `x11`, `macos`.
    pub backend: String,
    /// The owner paused control on this machine.
    pub control_paused: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cursor: Option<Point>,
    pub displays: Vec<DisplayInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frontmost_app: Option<String>,
    /// The screen is locked or asleep: captures and input will fail with `screen_locked`.
    pub locked: bool,
    pub permissions: Permissions,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SearchMatch {
    pub kind: EntryKind,
    /// With `content`: the first matching line's number, from 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub line: Option<u64>,
    /// Absolute path.
    pub path: String,
    pub size: u64,
    /// With `content`: that line, cut to 300 characters.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
}

/// A kept vendor session file, or a run of the agent dock (`dock` set), as history shows it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SessionView {
    pub author: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// Set when this row is a dock run, not a vendor file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dock: Option<DockRunView>,
    pub gone: bool,
    pub kept: bool,
    pub machine: String,
    pub machine_name: String,
    pub modified: u64,
    pub path: String,
    pub session: String,
    pub size: u64,
    pub vendor: String,
}

/// Where a share link stands.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ShareState {
    #[serde(rename = "live")]
    Live,
    #[serde(rename = "expired")]
    Expired,
    #[serde(rename = "revoked")]
    Revoked,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl ShareState {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Live => "live",
            Self::Expired => "expired",
            Self::Revoked => "revoked",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for ShareState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One share link, as listed: never its address, which was shown once.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ShareView {
    /// Browsers signed in through it now.
    pub browsers: u64,
    pub created_at: u64,
    pub expires_at: u64,
    pub id: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_used_at: Option<u64>,
    pub note: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revoked_at: Option<u64>,
    pub state: ShareState,
}

/// A task as the caller may see it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ShownTask {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub argv: Option<Vec<String>>,
    pub author: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    pub created: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<String>,
    pub id: i64,
    pub machine: String,
    pub machine_name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pid: Option<i64>,
    /// Started by a call from a paired client, encrypted end to end: the server never saw the
    /// command, so `argv` is empty.
    pub sealed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<i64>,
    pub state: TaskState,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ShowtimeGuideArgs {
    /// The language to speak to the user in, e.g. "Russian" or "de". Default: the user's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub language: Option<String>,
    /// The stage machine's OS (`sys_info` `os`). Default: the notes for every OS.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os: Option<Os>,
}

impl Default for ShowtimeGuideArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl ShowtimeGuideArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            language: None,
            os: None,
        }
    }

    /// The language to speak to the user in, e.g. "Russian" or "de". Default: the user's.
    #[must_use]
    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = Some(language.into());
        self
    }

    /// The stage machine's OS (`sys_info` `os`). Default: the notes for every OS.
    #[must_use]
    pub fn os(mut self, os: Os) -> Self {
        self.os = Some(os);
        self
    }
}

/// The agent's sign-in as this machine last saw a run of it end.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum SignIn {
    /// The last run reached the agent's vendor.
    #[serde(rename = "ok")]
    Ok,
    /// The last run failed for its sign-in (`reason: signed_out`); prompting it again fails the
    /// same way until its owner signs it in on the machine.
    #[serde(rename = "signed_out")]
    SignedOut,
    /// No run of it has ended since cmdop started, or the machine does not say.
    #[serde(rename = "unknown")]
    Unknown,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl SignIn {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ok => "ok",
            Self::SignedOut => "signed_out",
            Self::Unknown => "unknown",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for SignIn {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Where a stop stands.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum StopState {
    /// New work is refused; what ran is being ended.
    #[serde(rename = "stopping")]
    Stopping,
    /// Checked: nothing the machine program started for an agent runs, and no input is held.
    #[serde(rename = "stopped")]
    Stopped,
    /// Something did not end in time, goes on outside CMDOP, or could not be checked.
    #[serde(rename = "not_confirmed")]
    NotConfirmed,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl StopState {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Stopping => "stopping",
            Self::Stopped => "stopped",
            Self::NotConfirmed => "not_confirmed",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for StopState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// No arguments.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SysInfoArgs {}

impl Default for SysInfoArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl SysInfoArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {}
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SysInfoOut {
    /// `aarch64`, `x86_64`.
    pub arch: String,
    /// The commit that program was built from, 12 hex digits. Absent from an older program and
    /// from a build made outside git.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
    pub cpus: u32,
    /// That build had changes not in `commit` (a developer's build).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dirty: Option<bool>,
    /// Mounted file systems with their space, in bytes.
    pub disks: Vec<Disk>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub home: Option<String>,
    pub hostname: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kernel: Option<String>,
    pub memory_available: u64,
    pub memory_total: u64,
    /// `macos`, `linux`, `windows`.
    pub os: String,
    /// OS release, for example `15.5` or `Ubuntu 24.04`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub os_version: Option<String>,
    /// The version of the cmdop program that answered, `0.1.18`. Absent from an older program.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    /// Seconds since boot.
    pub uptime: u64,
    /// The user the machine program runs as.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
}

/// One bounded read; no persistent sampling or caller-selected paths.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SysMetricsArgs {}

impl Default for SysMetricsArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl SysMetricsArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {}
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct SysMetricsOut {
    /// Unix milliseconds when the observation request completed.
    pub observed_at_ms: u64,
    /// Raw charged CPU-time delta and local quota, only for a qualified visible
    /// cgroup-v2 root. This is not a host percentage or effective ancestor entitlement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_cgroup_cpu: Option<CgroupCpuObservation>,
    /// Current process's cgroup memory limits across the visible hierarchy, if known.
    /// Neither a host memory reading nor a guarantee of all hidden ancestor limits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_cgroup_memory: Option<CgroupMemoryObservation>,
    /// CPU execution percentage across the visible system, not the caller's cgroup quota.
    /// Absent if a valid counter delta could not be established.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_system_cpu: Option<CpuObservation>,
    /// Visible system memory, as reported by the OS/library; not container entitlement.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub visible_system_memory: Option<MemoryObservation>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaskOutputArgs {
    /// Return only the last this many lines (default 200, 0 for all the machine keeps).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lines: Option<u32>,
    /// Task id, as `task_start` or `tasks_list` returned it.
    pub task: u64,
    /// Wait for the task's end before the answer, 0 to 45 seconds (default 0; more counts as 45). An
    /// end sooner answers at once; a sealed call does not wait.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_secs: Option<u64>,
}

impl TaskOutputArgs {
    /// With what it must have; the rest has setters.
    pub fn new(task: u64) -> Self {
        Self {
            lines: None,
            task,
            wait_secs: None,
        }
    }

    /// Return only the last this many lines (default 200, 0 for all the machine keeps).
    #[must_use]
    pub fn lines(mut self, lines: u32) -> Self {
        self.lines = Some(lines);
        self
    }

    /// Wait for the task's end before the answer, 0 to 45 seconds (default 0; more counts as 45). An
    /// end sooner answers at once; a sealed call does not wait.
    #[must_use]
    pub fn wait_secs(mut self, wait_secs: u64) -> Self {
        self.wait_secs = Some(wait_secs);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaskOutputOut {
    /// Once the task has ended: its exit code, absent when a signal ended it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exit_code: Option<i32>,
    /// As in `exec_run`, once the task has ended.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub permission_missing: Option<PermissionMissing>,
    /// False once the task has ended.
    pub running: bool,
    /// Once the task has ended: the signal that ended it (Unix).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal: Option<i32>,
    pub task: u64,
    /// The terminal's screen and recent scrollback as text, terminal codes applied.
    pub text: String,
    /// The beginning is missing: `lines` cut it, or the machine no longer keeps it. Absent when
    /// not known (an older machine, or lost output).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncated: Option<bool>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaskStartArgs {
    /// Program and arguments, run directly without a shell. Give this or `command`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub argv: Option<Vec<String>>,
    /// Terminal width (default 120).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cols: Option<u16>,
    /// A shell command line, run as `/bin/sh -c <command>` in the terminal. Give this or `argv`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    /// Working folder. Default: the user's home folder.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    /// Terminal height (default 40).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<u16>,
}

impl Default for TaskStartArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskStartArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            argv: None,
            cols: None,
            command: None,
            cwd: None,
            rows: None,
        }
    }

    /// Program and arguments, run directly without a shell. Give this or `command`.
    #[must_use]
    pub fn argv(mut self, argv: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.argv = Some(argv.into_iter().map(Into::into).collect());
        self
    }

    /// Terminal width (default 120).
    #[must_use]
    pub fn cols(mut self, cols: u16) -> Self {
        self.cols = Some(cols);
        self
    }

    /// A shell command line, run as `/bin/sh -c <command>` in the terminal. Give this or `argv`.
    #[must_use]
    pub fn command(mut self, command: impl Into<String>) -> Self {
        self.command = Some(command.into());
        self
    }

    /// Working folder. Default: the user's home folder.
    #[must_use]
    pub fn cwd(mut self, cwd: impl Into<String>) -> Self {
        self.cwd = Some(cwd.into());
        self
    }

    /// Terminal height (default 40).
    #[must_use]
    pub fn rows(mut self, rows: u16) -> Self {
        self.rows = Some(rows);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaskStartOut {
    /// The page of this task in the owner's Workspace, for the user; the server adds it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<String>,
    pub pid: u32,
    /// The task's id: pass it to `task_output` and `task_stop`.
    pub task: u64,
}

/// Where a task is in its life. The store keeps it as text (`cmdop-store` writes only these five).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum TaskState {
    #[serde(rename = "running")]
    Running,
    /// Recorded; the machine has not said it started.
    #[serde(rename = "starting")]
    Starting,
    /// Exited: `code` or `signal` says how.
    #[serde(rename = "ended")]
    Ended,
    /// Did not start: `error` says why.
    #[serde(rename = "failed")]
    Failed,
    /// The machine went away while it ran; it may come back as `running`.
    #[serde(rename = "lost")]
    Lost,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl TaskState {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Running => "running",
            Self::Starting => "starting",
            Self::Ended => "ended",
            Self::Failed => "failed",
            Self::Lost => "lost",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for TaskState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaskStopArgs {
    /// Task id, as `task_start` or `tasks_list` returned it.
    pub task: u64,
}

impl TaskStopArgs {
    /// With what it must have; the rest has setters.
    pub fn new(task: u64) -> Self {
        Self { task }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TaskStopOut {
    /// The stop was sent; the ending arrives a moment later (`tasks_list`, `history_search`).
    pub stopping: bool,
    pub task: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TasksListArgs {
    /// Only this machine (name or id). Default: all machines.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub machine: Option<String>,
}

impl Default for TasksListArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl TasksListArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self { machine: None }
    }

    /// Only this machine (name or id). Default: all machines.
    #[must_use]
    pub fn machine(mut self, machine: impl Into<String>) -> Self {
        self.machine = Some(machine.into());
        self
    }
}

/// What `tasks_list` returns.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TasksListOut {
    /// Other processes on each online machine (`proc_list` there), by who started them.
    pub outside: Vec<Picture>,
    /// Tasks started through cmdop that still run.
    pub tasks: Vec<ShownTask>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TextTypeArgs {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub method: Option<TypeMethod>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observe: Option<Observe>,
    /// Press Enter afterwards.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub submit: Option<bool>,
    /// The text, literally (at most 10 000 characters). Not logged in clear in the audit.
    pub text: String,
}

impl TextTypeArgs {
    /// With what it must have; the rest has setters.
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            method: None,
            observe: None,
            submit: None,
            text: text.into(),
        }
    }

    /// Sets `method`.
    #[must_use]
    pub fn method(mut self, method: TypeMethod) -> Self {
        self.method = Some(method);
        self
    }

    /// Sets `observe`.
    #[must_use]
    pub fn observe(mut self, observe: Observe) -> Self {
        self.observe = Some(observe);
        self
    }

    /// Press Enter afterwards.
    #[must_use]
    pub fn submit(mut self, submit: bool) -> Self {
        self.submit = Some(submit);
        self
    }
}

/// What every input tool answers. `dispatched` means the event reached the OS, not that the app
/// did what the agent hoped: look (`observe`, or a capture) to know.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct TextTypeOut {
    /// Id of the audit line on the machine.
    pub audit_id: String,
    pub dispatched: bool,
    /// The frontmost app or window changed because of the action.
    pub foreground_changed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation: Option<Observation>,
    /// How long the screen took to go quiet after the action, in milliseconds.
    pub settled_ms: u64,
}

/// How far a prompted agent may act on the machine, lowest first. The ceiling's `agents.tier` is
/// the most; a call may ask for less.
///
/// There is no tier that writes or runs commands: a shell
/// can read the agent's own sign-in, and a written file in a project (`.claude/settings.json`,
/// `.git/hooks`, `.mcp.json`) runs code in the owner's next session of their own.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Tier {
    /// Answers in words; any attempt to use a tool ends the run (`tool_refused`).
    #[serde(rename = "text_only")]
    TextOnly,
    /// May read files in its folder; changes nothing and runs no commands.
    #[serde(rename = "read_only")]
    ReadOnly,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Tier {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::TextOnly => "text_only",
            Self::ReadOnly => "read_only",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Tier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Why a call did not return a result. The machine answers with this; the server and the SDK
/// decide by `code`, never by `message`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ToolError {
    pub code: ErrorCode,
    /// Machine-readable facts for the caller, per code (`permission_missing` carries the
    /// permission, who must act and where). Absent for most errors; never required to read
    /// `code`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<serde_json::Value>,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum TypeMethod {
    /// Pick by the text: keys for plain ASCII, paste otherwise.
    #[serde(rename = "auto")]
    Auto,
    /// Key events, one per character.
    #[serde(rename = "keys")]
    Keys,
    /// Through the clipboard; the clipboard is restored afterwards.
    #[serde(rename = "paste")]
    Paste,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl TypeMethod {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Auto => "auto",
            Self::Keys => "keys",
            Self::Paste => "paste",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for TypeMethod {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UiActArgs {
    pub action: UiAction,
    /// Element id from the latest `ui_snapshot`.
    pub element: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observe: Option<Observe>,
    /// The new value for `set_value`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl UiActArgs {
    /// With what it must have; the rest has setters.
    pub fn new(element: impl Into<String>, action: UiAction) -> Self {
        Self {
            action,
            element: element.into(),
            observe: None,
            value: None,
        }
    }

    /// Sets `observe`.
    #[must_use]
    pub fn observe(mut self, observe: Observe) -> Self {
        self.observe = Some(observe);
        self
    }

    /// The new value for `set_value`.
    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }
}

/// What every input tool answers. `dispatched` means the event reached the OS, not that the app
/// did what the agent hoped: look (`observe`, or a capture) to know.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UiActOut {
    /// Id of the audit line on the machine.
    pub audit_id: String,
    pub dispatched: bool,
    /// The frontmost app or window changed because of the action.
    pub foreground_changed: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub observation: Option<Observation>,
    /// How long the screen took to go quiet after the action, in milliseconds.
    pub settled_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum UiAction {
    #[serde(rename = "focus")]
    Focus,
    #[serde(rename = "toggle")]
    Toggle,
    #[serde(rename = "expand")]
    Expand,
    #[serde(rename = "collapse")]
    Collapse,
    /// Press, click or activate the element.
    #[serde(rename = "invoke")]
    Invoke,
    /// Replace the element's value with `value`.
    #[serde(rename = "set_value")]
    SetValue,
    /// Select the element's text.
    #[serde(rename = "select_text")]
    SelectText,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl UiAction {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Focus => "focus",
            Self::Toggle => "toggle",
            Self::Expand => "expand",
            Self::Collapse => "collapse",
            Self::Invoke => "invoke",
            Self::SetValue => "set_value",
            Self::SelectText => "select_text",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for UiAction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UiSnapshotArgs {
    /// Tree depth (default 12).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub depth: Option<u32>,
    /// At most this many elements (default 400, at most 3000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_elements: Option<u32>,
    /// Window id from `window_list` (default: the frontmost window).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<u64>,
}

impl Default for UiSnapshotArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl UiSnapshotArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self {
            depth: None,
            max_elements: None,
            window: None,
        }
    }

    /// Tree depth (default 12).
    #[must_use]
    pub fn depth(mut self, depth: u32) -> Self {
        self.depth = Some(depth);
        self
    }

    /// At most this many elements (default 400, at most 3000).
    #[must_use]
    pub fn max_elements(mut self, max_elements: u32) -> Self {
        self.max_elements = Some(max_elements);
        self
    }

    /// Window id from `window_list` (default: the frontmost window).
    #[must_use]
    pub fn window(mut self, window: u64) -> Self {
        self.window = Some(window);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UiSnapshotOut {
    pub elements: u32,
    /// Valid until the next snapshot; element ids belong to it.
    pub snapshot: String,
    /// The tree as indented text, one element per line: `[id] role "name" value (state)`.
    pub text: String,
    /// `depth`, `max_elements` or `time` when a limit cut the tree; absent when complete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub truncated: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub window: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UiWaitArgs {
    /// Give up after this long (default 5000, at most 30000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u64>,
    pub until: WaitFor,
    /// What to look for, for the first five conditions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

impl UiWaitArgs {
    /// With what it must have; the rest has setters.
    pub fn new(until: WaitFor) -> Self {
        Self {
            timeout_ms: None,
            until,
            value: None,
        }
    }

    /// Give up after this long (default 5000, at most 30000).
    #[must_use]
    pub fn timeout_ms(mut self, timeout_ms: u64) -> Self {
        self.timeout_ms = Some(timeout_ms);
        self
    }

    /// What to look for, for the first five conditions.
    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct UiWaitOut {
    /// The condition held before the timeout.
    pub met: bool,
    pub waited_ms: u64,
}

/// The durable stage of an upload, independent of an individual call.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum UploadState {
    /// More chunks or a final commit may be accepted.
    #[serde(rename = "uploading")]
    Uploading,
    /// The verified destination was published; receipt records the committed bytes.
    #[serde(rename = "committed")]
    Committed,
    /// The caller stopped the upload.
    #[serde(rename = "aborted")]
    Aborted,
    /// Its fixed lifetime elapsed before publication.
    #[serde(rename = "expired")]
    Expired,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl UploadState {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Uploading => "uploading",
            Self::Committed => "committed",
            Self::Aborted => "aborted",
            Self::Expired => "expired",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for UploadState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Who may open a preview.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum Visibility {
    /// Sign-in, or a share link.
    #[serde(rename = "private")]
    Private,
    /// Anyone.
    #[serde(rename = "public")]
    Public,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl Visibility {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Private => "private",
            Self::Public => "public",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for Visibility {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
pub enum WaitFor {
    #[serde(rename = "element_gone")]
    ElementGone,
    #[serde(rename = "text_gone")]
    TextGone,
    /// An element whose name or value contains `value` is there.
    #[serde(rename = "element_appears")]
    ElementAppears,
    /// The text `value` is in the tree.
    #[serde(rename = "text_appears")]
    TextAppears,
    /// A window of an app whose name contains `value` is on screen.
    #[serde(rename = "window_appears")]
    WindowAppears,
    /// The screen stopped changing.
    #[serde(rename = "screen_stable")]
    ScreenStable,
    /// A word this version does not know, as the server sent it.
    #[serde(untagged)]
    Unrecognized(String),
}

impl WaitFor {
    /// The word as it is sent.
    pub fn as_str(&self) -> &str {
        match self {
            Self::ElementGone => "element_gone",
            Self::TextGone => "text_gone",
            Self::ElementAppears => "element_appears",
            Self::TextAppears => "text_appears",
            Self::WindowAppears => "window_appears",
            Self::ScreenStable => "screen_stable",
            Self::Unrecognized(w) => w,
        }
    }
}

impl std::fmt::Display for WaitFor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WindowInfo {
    pub app: String,
    /// What `control` may do here: `allowed`, `ask` (not on the owner's list) or `denied`.
    pub consent: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display: Option<u32>,
    pub focused: bool,
    pub h: u32,
    pub id: u64,
    pub on_screen: bool,
    pub title: String,
    pub w: u32,
    /// Bounds in screen points.
    pub x: i32,
    pub y: i32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WindowListArgs {
    /// Only windows of this app (name or bundle id).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<String>,
}

impl Default for WindowListArgs {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowListArgs {
    /// With nothing set; every field has a setter.
    pub fn new() -> Self {
        Self { app: None }
    }

    /// Only windows of this app (name or bundle id).
    #[must_use]
    pub fn app(mut self, app: impl Into<String>) -> Self {
        self.app = Some(app.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct WindowListOut {
    pub truncated: bool,
    pub windows: Vec<WindowInfo>,
}

/// The most one encoded call or answer may hold.
pub const ENVELOPE_MAX_BYTES: usize = 16777216;
/// The most one piece of a result sent in pieces holds.
pub const PIECE_MAX_BYTES: usize = 65536;
