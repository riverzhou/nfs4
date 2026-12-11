//! QFS (EA "QFS" / RefPack-like) decompression.
//!
//! Verified against the retail NFS4 data. Format:
//!
//! ```text
//! byte 0:     0x10 | 0x11 (bit 0 set => 8 byte header instead of 5)
//! byte 1:     0xFB
//! bytes 2..5: uncompressed size, big endian, 24 bit
//! [bytes 5..8: unknown, present when (byte0 & 1) != 0]
//! stream:     command byte driven literal/copy pairs
//! ```
//!
//! The command encoding is documented in the decoder below. It is the same
//! algorithm used by the `LibOpenNFS` project (`QfsCompression.cpp`); the
//! implementation here is an independent Rust port and is fuzz-tested against
//! every `.QFS` file shipped with the game.

use crate::VfsError;

const MAGIC_0: u8 = 0x10;
const MAGIC_1: u8 = 0xFB;

/// True when `data` starts with a QFS header.
pub fn is_qfs(data: &[u8]) -> bool {
    data.len() >= 5 && (data[0] & 0xFE) == MAGIC_0 && data[1] == MAGIC_1
}

/// Declared uncompressed size (24 bit big endian).
pub fn qfs_size(data: &[u8]) -> Option<usize> {
    if data.len() < 5 {
        return None;
    }
    Some(((data[2] as usize) << 16) | ((data[3] as usize) << 8) | data[4] as usize)
}

/// Decompress a QFS stream. Rejects malformed/truncated input instead of
/// reading out of bounds.
pub fn decompress_qfs(input: &[u8]) -> Result<Vec<u8>, VfsError> {
    if !is_qfs(input) {
        return Err(VfsError::Qfs("missing 10 FB magic".into()));
    }
    let out_size = qfs_size(input).ok_or_else(|| VfsError::Qfs("truncated header".into()))?;
    // Sanity limit: the largest shipped QFS is a few MiB.
    if out_size == 0 || out_size > 64 * 1024 * 1024 {
        return Err(VfsError::Qfs(format!("implausible output size {out_size}")));
    }
    let mut out = Vec::with_capacity(out_size);
    let mut pos = if input[0] & 1 != 0 { 8 } else { 5 };
    if pos >= input.len() {
        return Err(VfsError::Qfs("truncated header".into()));
    }

    let read = |pos: &mut usize| -> Result<u8, VfsError> {
        let b = *input
            .get(*pos)
            .ok_or_else(|| VfsError::Qfs("unexpected end of stream".into()))?;
        *pos += 1;
        Ok(b)
    };

    loop {
        let cmd = read(&mut pos)?;
        if cmd >= 0xFC {
            // End of stream, followed by up to 3 literal bytes.
            let n = (cmd & 3) as usize;
            copy_literals(input, &mut pos, &mut out, n, out_size)?;
            if out.len() != out_size {
                return Err(VfsError::Qfs(format!(
                    "end of stream at {} of {out_size} bytes",
                    out.len()
                )));
            }
            break;
        }
        if cmd >= 0xE0 {
            // Long literal run: (cmd & 0x1F) * 4 + 4 bytes.
            let n = ((cmd & 0x1F) as usize) * 4 + 4;
            copy_literals(input, &mut pos, &mut out, n, out_size)?;
            continue;
        }

        let b1 = read(&mut pos)?;
        let (lit, copy, offset) = if cmd < 0x80 {
            let lit = (cmd & 3) as usize;
            let copy = ((cmd & 0x1C) >> 2) as usize + 3;
            let offset = ((cmd >> 5) as usize) * 256 + b1 as usize + 1;
            (lit, copy, offset)
        } else if cmd < 0xC0 {
            let b2 = read(&mut pos)?;
            let lit = (b1 >> 6) as usize;
            let copy = (cmd & 0x3F) as usize + 4;
            let offset = ((b1 & 0x3F) as usize) * 256 + b2 as usize + 1;
            (lit, copy, offset)
        } else {
            let b2 = read(&mut pos)?;
            let b3 = read(&mut pos)?;
            let lit = (cmd & 3) as usize;
            let copy = (((cmd >> 2) & 3) as usize) * 256 + b3 as usize + 5;
            let offset = (((cmd & 0x10) as usize) << 12) + (b1 as usize) * 256 + b2 as usize + 1;
            (lit, copy, offset)
        };

        copy_literals(input, &mut pos, &mut out, lit, out_size)?;
        if offset == 0 || offset > out.len() {
            return Err(VfsError::Qfs(format!(
                "back-reference offset {offset} out of range ({} written)",
                out.len()
            )));
        }
        if out.len() + copy > out_size {
            return Err(VfsError::Qfs("copy overruns declared size".into()));
        }
        let start = out.len() - offset;
        for i in 0..copy {
            let b = out[start + i];
            out.push(b);
        }
    }
    Ok(out)
}

fn copy_literals(
    input: &[u8],
    pos: &mut usize,
    out: &mut Vec<u8>,
    n: usize,
    out_size: usize,
) -> Result<(), VfsError> {
    if n == 0 {
        return Ok(());
    }
    if out.len() + n > out_size || *pos + n > input.len() {
        return Err(VfsError::Qfs("literal run out of bounds".into()));
    }
    out.extend_from_slice(&input[*pos..*pos + n]);
    *pos += n;
    Ok(())
}

/// Decompress if the payload is QFS, otherwise return it unchanged.
pub fn maybe_decompress(data: &[u8]) -> Result<Vec<u8>, VfsError> {
    if is_qfs(data) {
        decompress_qfs(data)
    } else {
        Ok(data.to_vec())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tiny hand-built stream: 4 literals "NFS4", no back references.
    #[test]
    fn literal_only_stream() {
        let mut s = vec![0x10, 0xFB, 0, 0, 4];
        s.push(0xE0); // literal run of 4
        s.extend_from_slice(b"NFS4");
        s.push(0xFC); // end, 0 extra literals
        assert_eq!(decompress_qfs(&s).unwrap(), b"NFS4");
    }

    #[test]
    fn rejects_garbage() {
        assert!(decompress_qfs(b"not qfs").is_err());
    }
}
