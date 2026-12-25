//! Your computers' tools from a program: the same tools AI agents call through MCP, with typed arguments and results,
//! under the access you gave the token, and with a record of each call.
//!
//! ```no_run
//! # async fn f() -> Result<(), cmdop::Error> {
//! let client = cmdop::connect()?; // CMDOP_URL and CMDOP_TOKEN
//! let out = client.machine("box").run("uptime").await?;
//! print!("{}", out.stdout);
//! # Ok(())
//! # }
//! ```
//!
//! Dropping a call that is not finished, or a [`Run`], stops it on the computer. The crate runs on Tokio.

mod call;
mod carrier;
mod client;
mod error;
mod generated {
    pub(crate) mod tools;
    pub(crate) mod types;
}
mod http;
mod long_call;
mod run;
mod screen;
mod upload;

pub use call::{Call, Capability};
pub use carrier::{Answer, BoxFuture, Carrier, Lines, MemoryCarrier, Reply, StreamLine};
pub use client::{Builder, Client, Machine, connect};
pub use error::{CarrierError, Diagnostic, Error, Refusal};
pub use generated::types::ErrorCode;
pub use http::HttpCarrier;
pub use run::{Piece, Run};
pub use screen::{DecodedImage, Screenshot};
pub use upload::{Upload, UploadError, UploadProgress};

/// Every argument and result of every tool.
pub mod types {
    pub use crate::generated::types::*;
}

/// The tools of a machine by their first word: [`Machine::fs`] gives [`groups::Fs`].
pub mod groups {
    pub use crate::generated::tools::*;
}

/// The version of this crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
