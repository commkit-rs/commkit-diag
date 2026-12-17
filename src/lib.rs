#![no_std]

mod channel;
mod exchange;
mod message;

pub use channel::{DiagnosticChannel, Received};
pub use commkit::{TransportChannel, TransportChannelError};
pub use exchange::{Deadline, ExchangeError, ExchangeOutcome, Phase, Reply, Transaction};
pub use message::{ResponseEnvelope, classify_response, write_message, write_parts};
