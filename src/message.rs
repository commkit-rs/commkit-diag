use commkit::MessageBuffer;

/// Classification before the service-specific echo checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseEnvelope<'a, N> {
    Positive(&'a [u8]),
    Negative(N),
    Unmatched,
    Malformed,
}

/// Match the request SID and optional KWP escape identifier. The protocol's
/// negative-response parser validates the payload and returns its echo and NRC.
pub fn classify_response<'a, N>(
    sid: u8,
    manufacturer: Option<u8>,
    pdu: &'a [u8],
    negative: impl FnOnce(&'a [u8]) -> Option<(Option<u8>, N)>,
) -> ResponseEnvelope<'a, N> {
    use ResponseEnvelope::*;
    match pdu {
        [0x7f, rejected, ..] if *rejected == sid => match negative(&pdu[1..]) {
            Some((id, nrc)) if id == manufacturer => Negative(nrc),
            Some(_) => Unmatched,
            None => Malformed,
        },
        [id, payload @ ..] if *id != 0x7f && *id == sid.wrapping_add(0x40) => {
            match (manufacturer, payload.first()) {
                (Some(_), None) => Malformed,
                (Some(expected), Some(id)) if expected != *id => Unmatched,
                _ => Positive(payload),
            }
        }
        _ => Unmatched,
    }
}

/// Check the entire length before changing the destination.
pub fn write_parts(out: &mut [u8], parts: &[&[u8]]) -> Option<usize> {
    let len = parts
        .iter()
        .try_fold(0usize, |n, p| n.checked_add(p.len()))?;
    let mut dest = out.get_mut(..len)?;
    for part in parts {
        let (head, tail) = dest.split_at_mut(part.len());
        head.copy_from_slice(part);
        dest = tail;
    }
    Some(len)
}

/// Build an SID-prefixed PDU directly in caller-owned storage.
pub fn write_message<M: MessageBuffer>(inner: &mut M, sid: u8, payload: &[u8]) -> Option<()> {
    let capacity = inner.capacity();
    let len = write_parts(&mut inner.storage_mut()[..capacity], &[&[sid], payload])?;
    inner.set_len(len).ok()
}
