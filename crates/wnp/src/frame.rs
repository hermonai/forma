//! One message on the wire: its length as four bytes, most significant first, then that many
//! bytes of UTF-8 JSON.
#![cfg_attr(not(unix), allow(dead_code))]
use std::io::{Error, ErrorKind, Read, Result, Write};

use serde_json::Value;

/// The longest message taken or sent, in bytes.
pub const MAX_FRAME: usize = 64 * 1024 * 1024;

/// The next message of at most `max` bytes; `None` when the other side has closed the connection
/// between two messages.
pub(crate) fn read(from: &mut impl Read, max: usize) -> Result<Option<Value>> {
    let mut head = [0u8; 4];
    let mut got = 0;
    while got < head.len() {
        match from.read(head.get_mut(got..).unwrap_or_default()) {
            Ok(0) if got == 0 => return Ok(None),
            Ok(0) => return Err(ErrorKind::UnexpectedEof.into()),
            Ok(n) => got += n,
            Err(e) if e.kind() == ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    let length = u32::from_be_bytes(head) as usize;
    if length > max {
        return Err(Error::new(ErrorKind::InvalidData, format!("a message of {length} bytes is longer than the {max} taken")));
    }
    // Read as it arrives: a length nobody sends the bytes for takes no memory.
    let mut body = Vec::new();
    from.take(length as u64).read_to_end(&mut body)?;
    if body.len() < length {
        return Err(ErrorKind::UnexpectedEof.into());
    }
    serde_json::from_slice(&body).map(Some).map_err(|e| Error::new(ErrorKind::InvalidData, e))
}

/// Sends `message` whole.
pub(crate) fn write(to: &mut impl Write, message: &Value) -> Result<()> {
    let body = serde_json::to_vec(message)?;
    if body.len() > MAX_FRAME {
        return Err(Error::new(
            ErrorKind::InvalidData,
            format!("the answer is {} bytes, longer than the {MAX_FRAME} a message may have", body.len()),
        ));
    }
    let length = u32::try_from(body.len()).map_err(|e| Error::new(ErrorKind::InvalidData, e))?;
    let mut whole = Vec::with_capacity(body.len() + 4);
    whole.extend_from_slice(&length.to_be_bytes());
    whole.extend_from_slice(&body);
    to.write_all(&whole)?;
    to.flush()
}
