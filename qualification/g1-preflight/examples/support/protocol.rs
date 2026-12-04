use local_connect_model_primitives::identity::Identity;
use serde::Deserialize;
use std::io::{self, BufRead, Read};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Target {
    pub(super) host: Identity,
    pub(super) server: Identity,
    pub(super) start_id: String,
}
pub(super) fn frame(reader: &mut impl BufRead, cap: usize) -> io::Result<Vec<u8>> {
    let mut bytes = Vec::new();
    reader
        .take((cap + 1) as u64)
        .read_until(b'\n', &mut bytes)?;
    if bytes.pop() != Some(b'\n') {
        return Err(io::Error::other("invalid proof frame"));
    }
    Ok(bytes)
}

pub(super) fn finish(reader: &mut impl BufRead) -> io::Result<()> {
    if frame(reader, 16)? != b"finish" {
        return Err(io::Error::other("missing drain acknowledgement"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn frame_requires_a_complete_line_within_its_bound() {
        assert_eq!(frame(&mut &b"abc\n"[..], 3).unwrap(), b"abc");
        assert!(frame(&mut &b"abc"[..], 3).is_err());
        assert!(frame(&mut &b"abcd\n"[..], 3).is_err());
    }

    #[test]
    fn drain_requires_the_observer_acknowledgement() {
        assert!(finish(&mut &b"finish\n"[..]).is_ok());
        assert!(finish(&mut &b"other\n"[..]).is_err());
    }
}
