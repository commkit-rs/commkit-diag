use commkit::{Instant, Transport};
use commkit_link_can::{CanFrame, CanId};
use commkit_diag::{DiagnosticChannel, TransportChannel, TransportChannelError};
use commkit_tp_iso_15765_2::{IsoTpError, IsoTpTransport};
fn at(t: u64) -> Instant {
    Instant::from_ticks(t)
}
#[test]
fn channel_uses_actual_tx_capacity_and_waits_for_physical_completion() {
    let mut t = IsoTpTransport::<32, 4>::default();
    TransportChannel::new(&mut t).send(&(), &[1; 20]).unwrap();
    assert_eq!(TransportChannel::new(&mut t).poll_transmit(at(0)), Ok(None));
    let p = t.packet_tx(at(0)).unwrap();
    t.packet_tx_failed(p.token, IsoTpError::LinkFailure)
        .unwrap();
    assert_eq!(
        TransportChannel::new(&mut t).poll_transmit(at(1)),
        Err(TransportChannelError::Transport(IsoTpError::LinkFailure))
    );
    TransportChannel::new(&mut t).send(&(), &[1]).unwrap();
    assert_eq!(
        TransportChannel::new(&mut t).poll_receive(&mut [0; 4]),
        Ok(None)
    );
    let p = t.packet_tx(at(2)).unwrap();
    t.packet_tx_done(p.token, at(3)).unwrap();
    assert_eq!(
        TransportChannel::new(&mut t).poll_transmit(at(10)),
        Ok(Some(at(3)))
    );
}
#[test]
fn receive_buffer_overflow_keeps_message_available_for_retry() {
    let mut t = IsoTpTransport::<4, 32>::default();
    t.packet_rx(
        CanFrame::new(CanId::Standard(1), false, false, false, &[3, 1, 2, 3]).unwrap(),
        at(0),
    )
    .unwrap();
    assert_eq!(
        TransportChannel::new(&mut t).poll_receive(&mut [0; 2]),
        Err(TransportChannelError::MessageTooLong)
    );
    let mut buffer = [0; 3];
    let received = TransportChannel::new(&mut t)
        .poll_receive(&mut buffer)
        .unwrap()
        .unwrap();
    assert_eq!(received.len, 3);
    assert_eq!(buffer, [1, 2, 3]);
    assert!(t.received().is_none());
}
#[test]
fn transport_timeout_is_exposed_in_channel() {
    let mut t = IsoTpTransport::<32, 32>::default();
    t.write(&[1; 20]).unwrap();
    let p = t.packet_tx(at(0)).unwrap();
    t.packet_tx_done(p.token, at(1)).unwrap();
    t.poll(at(1_000_001));
    assert_eq!(
        TransportChannel::new(&mut t).poll_receive(&mut [0; 32]),
        Err(TransportChannelError::Transport(IsoTpError::TimeoutBs))
    );
}
