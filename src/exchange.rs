pub use commkit::Deadline;

pub type ExchangeOutcome<T, E> = Result<T, ExchangeError<E>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExchangeError<E> {
    TimedOut,
    Transport(E),
    InvalidResponse,
}

use commkit::{Duration, Instant, MessageChannel};

/// A complete received message. Service and route matching remain protocol-specific.
pub struct Reply<'a, M> {
    pub metadata: M,
    pub pdu: &'a [u8],
}

/// The pending phase waits for a final response even when positive responses
/// were originally suppressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Transmitting,
    FirstResponse,
    Pending,
}

/// An active diagnostic request. The protocol owns the route and chooses
/// the timeout for each phase. Dropping the transaction cancels its timers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Transaction<R = ()> {
    pub request_sid: u8,
    pub route: R,
    phase: Phase,
    suppressed: bool,
    deadline: Deadline<Instant>,
}

impl<R> Transaction<R> {
    pub fn new(
        request_sid: u8,
        route: R,
        suppressed: bool,
        now: Instant,
        timeout: Duration,
    ) -> Self {
        Self {
            request_sid,
            route,
            suppressed,
            phase: Phase::Transmitting,
            deadline: Deadline::after(now, timeout),
        }
    }

    pub const fn phase(&self) -> Phase {
        self.phase
    }
    pub fn expired(&self, now: Instant) -> bool {
        self.deadline.elapsed(now)
    }
    pub fn no_response_expected(&self) -> bool {
        self.suppressed && self.phase == Phase::FirstResponse
    }

    /// Poll TX before testing the current time. An earlier confirmation can
    /// already be queued when the caller polls after the transmission deadline.
    /// On timeout, no_response_expected distinguishes intentional suppression.
    pub fn poll_channel<'a, C: MessageChannel>(
        &mut self,
        now: Instant,
        p2: Duration,
        channel: &mut C,
        rx: &'a mut [u8],
    ) -> ExchangeOutcome<Option<Reply<'a, C::RxMetadata>>, C::Error> {
        if self.phase == Phase::Transmitting
            && let Some(at) = channel
                .poll_transmit(now)
                .map_err(ExchangeError::Transport)?
        {
            if self.expired(at) {
                return Err(ExchangeError::TimedOut);
            }
            self.transmitted(at, p2);
        }
        if self.expired(now) {
            return Err(ExchangeError::TimedOut);
        }
        if self.phase == Phase::Transmitting {
            return Ok(None);
        }
        let Some(message) = channel.poll_receive(rx).map_err(ExchangeError::Transport)? else {
            return Ok(None);
        };
        let pdu = rx
            .get(..message.len)
            .ok_or(ExchangeError::InvalidResponse)?;
        Ok(Some(Reply {
            metadata: message.metadata,
            pdu,
        }))
    }

    /// Start P2 on physical completion only. A late confirmation cannot revive a timeout.
    pub fn transmitted(&mut self, at: Instant, timeout: Duration) {
        if self.phase == Phase::Transmitting && !self.expired(at) {
            self.phase = Phase::FirstResponse;
            self.deadline = Deadline::after(at, timeout);
        }
    }

    /// Restart P2* on each matching pending response.
    pub fn pending(&mut self, now: Instant, timeout: Duration) {
        if self.phase != Phase::Transmitting && !self.expired(now) {
            self.phase = Phase::Pending;
            self.deadline = Deadline::after(now, timeout);
        }
    }
}
