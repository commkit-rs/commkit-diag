pub use commkit::Deadline;

pub type ExchangeOutcome<T, E> = Result<T, ExchangeError<E>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExchangeError<E> {
    TimedOut,
    Transport(E),
    InvalidResponse,
}
