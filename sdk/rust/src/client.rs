use std::env;
use std::fmt;
use std::sync::Arc;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::call::{Call, Capability, settle};
use crate::carrier::Carrier;
use crate::types::{CallRequest, MachineRow};
use crate::{Error, ErrorCode, HttpCarrier, Run, long_call};

/// Connects with the address from `CMDOP_URL` and the token from `CMDOP_TOKEN`. It sends nothing yet.
pub fn connect() -> Result<Client, Error> {
    Client::builder().connect()
}

/// Your machines, and the tools the server answers itself as methods. Cloning it is cheap.
#[derive(Clone)]
pub struct Client {
    carrier: Arc<dyn Carrier>,
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("carrier", &self.carrier.name())
            .finish()
    }
}

/// How to connect; see [`Client::builder`].
#[derive(Default)]
#[must_use]
pub struct Builder {
    token: Option<String>,
    url: Option<String>,
    contour: Option<String>,
    http: Option<reqwest::Client>,
    carrier: Option<Arc<dyn Carrier>>,
}

impl fmt::Debug for Builder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Builder")
            .field("url", &self.url)
            .field("contour", &self.contour)
            .field("token", &self.token.as_ref().map(|_| "…"))
            .finish_non_exhaustive()
    }
}

impl Builder {
    /// The agent's token, instead of `CMDOP_TOKEN`.
    pub fn token(mut self, token: impl Into<String>) -> Self {
        self.token = Some(token.into());
        self
    }

    /// Your page's address (`https://<workspace>.cmdop.dev`), instead of `CMDOP_URL`.
    pub fn url(mut self, url: impl Into<String>) -> Self {
        self.url = Some(url.into());
        self
    }

    /// Only the `<workspace>` of `https://<workspace>.cmdop.dev`.
    pub fn contour(mut self, address: impl Into<String>) -> Self {
        self.contour = Some(address.into());
        self
    }

    /// An HTTP client of your own. A timeout on it also ends long streams.
    pub fn http_client(mut self, client: reqwest::Client) -> Self {
        self.http = Some(client);
        self
    }

    /// A carrier of your own: a [`MemoryCarrier`](crate::MemoryCarrier) in a test. Address and token are then not needed.
    pub fn carrier(mut self, carrier: impl Carrier) -> Self {
        self.carrier = Some(Arc::new(carrier));
        self
    }

    pub fn connect(self) -> Result<Client, Error> {
        if let Some(carrier) = self.carrier {
            return Ok(Client { carrier });
        }
        let set = |v: Option<String>, name: &str| {
            v.or_else(|| env::var(name).ok()).filter(|v| !v.is_empty())
        };
        let config = |m: &str| Error::Config(format!("cmdop: {m}"));
        let token = set(self.token, "CMDOP_TOKEN")
            .ok_or_else(|| config("no token; set CMDOP_TOKEN or use Client::builder().token(…)"))?;
        let url = match (self.url, self.contour) {
            (Some(_), Some(_)) => return Err(config("give url or contour, not both")),
            (None, Some(c))
                if !c.is_empty()
                    && c.bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') =>
            {
                format!("https://{c}.cmdop.dev")
            }
            (None, Some(c)) => return Err(config(&format!("{c:?} is not a contour address"))),
            (url, None) => set(url, "CMDOP_URL").unwrap_or_default(),
        };
        if !url.starts_with("https://") && !url.starts_with("http://") {
            return Err(config(
                "no address; set CMDOP_URL (your page's address, https://<workspace>.cmdop.dev) or use Client::builder().url(…)",
            ));
        }
        Ok(Client {
            carrier: Arc::new(HttpCarrier::new(&url, &token, self.http)?),
        })
    }
}

fn request(tool: &str, machine: Option<&str>, args: &impl Serialize) -> Result<CallRequest, Error> {
    let args = serde_json::to_value(args).map_err(|e| {
        Error::refused(
            ErrorCode::BadArgs,
            format!("the arguments of {tool} cannot be written as JSON: {e}"),
        )
    })?;
    let req = CallRequest::new(tool).args(args);
    Ok(match machine {
        Some(m) => req.machine(m),
        None => req,
    })
}

impl Client {
    pub fn builder() -> Builder {
        Builder::default()
    }

    /// The name of the channel in use.
    pub fn carrier(&self) -> &'static str {
        self.carrier.name()
    }

    /// Your machines.
    pub async fn machines(&self) -> Result<Vec<MachineRow>, Error> {
        serde_json::from_value(settle(self.carrier.machines().await?)?).map_err(Error::Decode)
    }

    /// A machine by its id or unique name.
    pub fn machine(&self, name: impl Into<String>) -> Machine {
        Machine {
            client: self.clone(),
            name: Some(name.into()),
        }
    }

    /// The one machine that is online; the server decides, and refuses when there are several.
    pub fn only_machine(&self) -> Machine {
        Machine {
            client: self.clone(),
            name: None,
        }
    }

    /// Runs any tool by its name: for a tool newer than this crate.
    pub fn call(&self, tool: &str, machine: Option<&str>, args: impl Serialize) -> Call<Value> {
        self.call_as(tool, machine, &args)
    }

    /// Runs any tool by its name as a streamed call. Only `exec_run` sends pieces.
    pub fn stream(&self, tool: &str, machine: Option<&str>, args: impl Serialize) -> Run<Value> {
        self.follow(tool, machine, &args)
    }

    pub(crate) fn call_as<T: DeserializeOwned + Send + 'static>(
        &self,
        tool: &str,
        machine: Option<&str>,
        args: &impl Serialize,
    ) -> Call<T> {
        Call::new(Arc::clone(&self.carrier), request(tool, machine, args))
    }

    pub(crate) fn follow<T: DeserializeOwned>(
        &self,
        tool: &str,
        machine: Option<&str>,
        args: &impl Serialize,
    ) -> Run<T> {
        Run::new(
            self.carrier.name(),
            request(tool, machine, args).map(|r| self.carrier.stream(r)),
        )
    }

    pub(crate) fn form(
        &self,
        tool: &'static str,
        name: String,
        args: Result<Value, serde_json::Error>,
    ) -> Capability {
        Capability {
            carrier: Arc::clone(&self.carrier),
            tool,
            name,
            args,
            machine: None,
            deadline: long_call::DEADLINE,
        }
    }
}

/// One of your computers: every tool as a method (`fs_read`), the same under its group (`fs().read`), and the short forms
/// `run`, `stream`, `screenshot` and `info`. Cloning it is cheap.
#[derive(Debug, Clone)]
pub struct Machine {
    client: Client,
    name: Option<String>,
}

impl Machine {
    /// The name or id it was asked for by.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub(crate) fn call<T: DeserializeOwned + Send + 'static>(
        &self,
        tool: &str,
        args: &impl Serialize,
    ) -> Call<T> {
        self.client.call_as(tool, self.name.as_deref(), args)
    }

    /// Asks the server about this machine; without a name about the one that is online.
    pub(crate) fn ask<T: DeserializeOwned + Send + 'static>(&self, tool: &str) -> Call<T> {
        let args = match &self.name {
            Some(name) => serde_json::json!({ "machine": name }),
            None => serde_json::json!({}),
        };
        self.client.call_as(tool, None, &args)
    }

    pub(crate) fn follow<T: DeserializeOwned>(&self, tool: &str, args: &impl Serialize) -> Run<T> {
        self.client.follow(tool, self.name.as_deref(), args)
    }
}
