//! EA sound banks (`BNKl`) and the EA ADPCM codec used by NFS4.
//!
//! Layout verified against 282 banks / 7,175 slot variants and the
//! `eacsnd.dll` playback model (see `docs/ASSET_FORMATS.md` §7):
//!
//! ```text
//! 0x00 "BNKl"
//! 0x04 u8  version (2, 4, 5)
//! 0x06 u16 slot count
//! 0x0c | 0x14  u32 slot table (relative offset to a PT header, 0 = empty)
//! PT header: "PT\0\0", then {u8 code; u8 len; payload[len]} ...
//!            0xFF ends a header set, 0xFE starts another variant
//! ```
//!
//! Codec 0 is signed PCM; codec 7 is EA ADPCM (28 frames per group, 15 bytes
//! per channel per group). Codec 9 is EA MicroTalk, decoded by `crate::microtalk`.

use crate::AssetError;

const BNK_MAGIC: u32 = 0x6C4B_4E42; // "BNKl" little endian
const GROUP_FRAMES: usize = 28;

/// EA ADPCM predictor coefficients (20 entries, four per predictor).
const COEF: [i32; 20] = [
    0, 240, 460, 392, 0, 0, -208, -220, 0, 1, 3, 4, 7, 8, 10, 11, 0, -1, -3, -4,
];

#[derive(Debug, Clone)]
pub struct PtHeader {
    pub bits: u32,
    pub channels: u32,
    pub codec: u32,
    pub sample_rate: u32,
    pub frames: u32,
    pub loop_start: u32,
    pub loop_end: u32,
    pub data_offset: u32,
}

impl Default for PtHeader {
    fn default() -> Self {
        // The retail banks often omit 0x82/0x84/0x81; eacsnd's defaults are
        // mono 16-bit 22.05 kHz PCM.
        Self {
            bits: 16,
            channels: 1,
            codec: 0,
            sample_rate: 22050,
            frames: 0,
            loop_start: 0,
            loop_end: 0,
            data_offset: 0,
        }
    }
}

pub struct Bank {
    pub version: u32,
    pub slots: Vec<Vec<PtHeader>>,
    pub data: Vec<u8>,
}

impl Bank {
    pub fn filled_slots(&self) -> usize {
        self.slots.iter().filter(|s| !s.is_empty()).count()
    }

    pub fn variants(&self) -> usize {
        self.slots.iter().map(|s| s.len()).sum()
    }

    /// Decode one slot variant to interleaved i16 PCM.
    pub fn decode(&self, slot: usize, variant: usize) -> Result<Vec<i16>, AssetError> {
        let headers = self
            .slots
            .get(slot)
            .ok_or(AssetError::BadValue("BNK slot index"))?;
        let h = headers
            .get(variant)
            .ok_or(AssetError::BadValue("BNK variant index"))?;
        match h.codec {
            0 => self.decode_pcm(h),
            7 => self.decode_adpcm(h),
            9 => {
                let start = h.data_offset as usize;
                let raw = self.data.get(start..).ok_or(AssetError::Truncated)?;
                crate::microtalk::decode(raw, h.frames as usize, h.channels as u16)
            }
            _ => Err(AssetError::Unsupported("BNK codec")),
        }
    }

    fn decode_pcm(&self, h: &PtHeader) -> Result<Vec<i16>, AssetError> {
        let n = (h.frames as usize)
            .checked_mul(h.channels as usize)
            .ok_or(AssetError::BadValue("BNK frame count"))?;
        let bps = (h.bits / 8).max(1) as usize;
        let start = h.data_offset as usize;
        let end = start
            .checked_add(n * bps)
            .ok_or(AssetError::BadValue("BNK data offset"))?;
        let raw = self.data.get(start..end).ok_or(AssetError::Truncated)?;
        let mut out = Vec::with_capacity(n);
        if bps == 1 {
            out.extend(raw.iter().map(|&b| (b as i8 as i16) << 8));
        } else {
            out.extend(
                raw.as_chunks::<2>()
                    .0
                    .iter()
                    .map(|c| i16::from_le_bytes([c[0], c[1]])),
            );
        }
        Ok(out)
    }

    fn decode_adpcm(&self, h: &PtHeader) -> Result<Vec<i16>, AssetError> {
        let ch = h.channels.max(1) as usize;
        if ch > 2 {
            return Err(AssetError::Unsupported("EA ADPCM >2 channels"));
        }
        let frames = h.frames as usize;
        let groups = frames.div_ceil(GROUP_FRAMES);
        let group_bytes = 15 * ch;
        let start = h.data_offset as usize;
        let end = start + groups * group_bytes;
        let data = self.data.get(start..end).ok_or(AssetError::Truncated)?;

        let mut out = vec![0i16; frames * ch];
        let mut state = [(0i32, 0i32); 2];
        for frame in 0..frames {
            let g = (frame / GROUP_FRAMES) * group_bytes;
            let w = frame % GROUP_FRAMES;
            for c in 0..ch {
                let (pred, shift, nibble) = if ch == 1 {
                    let pred = (data[g] >> 4) as i32;
                    let shift = (data[g] & 0x0F) as i32;
                    let byte = data[g + 1 + w / 2];
                    let nib = if w.is_multiple_of(2) {
                        byte >> 4
                    } else {
                        byte & 0x0F
                    };
                    (pred, shift, nib as i32)
                } else {
                    let sh = if c == 0 { 4 } else { 0 };
                    let pred = ((data[g] >> sh) & 0x0F) as i32;
                    let shift = ((data[g + 1] >> sh) & 0x0F) as i32;
                    let nib = ((data[g + 2 + w] >> sh) & 0x0F) as i32;
                    (pred, shift, nib)
                };
                out[frame * ch + c] = expand(nibble, pred, shift, &mut state[c]);
            }
        }
        Ok(out)
    }
}

fn expand(nibble: i32, predictor: i32, shift: i32, st: &mut (i32, i32)) -> i16 {
    let signed = if nibble >= 8 { nibble - 16 } else { nibble };
    let residual = signed * (1 << (20 - shift.clamp(0, 20)));
    let predicted =
        residual + st.0 * COEF[predictor as usize] + st.1 * COEF[predictor as usize + 4];
    let sample = ((predicted + 128) >> 8).clamp(-32768, 32767);
    st.1 = st.0;
    st.0 = sample;
    sample as i16
}

pub fn parse_bank(bytes: &[u8]) -> Result<Bank, AssetError> {
    if bytes.len() < 12 || u32::from_le_bytes(bytes[0..4].try_into().unwrap()) != BNK_MAGIC {
        return Err(AssetError::BadMagic("BNKl"));
    }
    let version = bytes[4] as u32;
    if !matches!(version, 2 | 4 | 5) {
        return Err(AssetError::Unsupported("BNK version"));
    }
    let count = u16::from_le_bytes([bytes[6], bytes[7]]) as usize;
    if count > 4096 {
        return Err(AssetError::BadValue("BNK slot count"));
    }
    let table = if version == 2 { 12 } else { 20 };
    if table + count * 4 > bytes.len() {
        return Err(AssetError::Truncated);
    }
    let mut slots = Vec::with_capacity(count);
    for slot in 0..count {
        let rel = u32::from_le_bytes(
            bytes[table + 4 * slot..table + 4 * slot + 4]
                .try_into()
                .unwrap(),
        ) as usize;
        if rel == 0 {
            slots.push(Vec::new());
            continue;
        }
        let hdr = table + 4 * slot + rel;
        slots.push(parse_pt_headers(bytes, hdr)?);
    }
    Ok(Bank {
        version,
        slots,
        data: bytes.to_vec(),
    })
}

fn parse_pt_headers(data: &[u8], offset: usize) -> Result<Vec<PtHeader>, AssetError> {
    if data.get(offset..offset + 4) != Some(b"PT\0\0") {
        return Err(AssetError::BadMagic("PT"));
    }
    let mut headers = vec![PtHeader::default()];
    let mut pos = offset + 4;
    let mut terminated = false;
    while pos < data.len() {
        let code = data[pos];
        pos += 1;
        if code == 0xFF {
            terminated = true;
            break;
        }
        if code == 0xFE {
            headers.push(PtHeader::default());
            continue;
        }
        if code == 0xFC || code == 0xFD {
            continue;
        }
        let mut len = *data.get(pos).ok_or(AssetError::Truncated)? as usize;
        pos += 1;
        if len == 0xFF {
            len = u32::from_be_bytes(
                data.get(pos..pos + 4)
                    .ok_or(AssetError::Truncated)?
                    .try_into()
                    .unwrap(),
            ) as usize;
            pos += 4;
        }
        let payload = data.get(pos..pos + len).ok_or(AssetError::Truncated)?;
        pos += len;
        let value = if len <= 4 {
            payload.iter().fold(0u32, |acc, &b| (acc << 8) | b as u32)
        } else {
            0
        };
        let h = headers.last_mut().unwrap();
        match code {
            0x81 => h.bits = value,
            0x82 => h.channels = value,
            0x83 => h.codec = value,
            0x84 => h.sample_rate = value,
            0x85 => h.frames = value,
            0x86 => h.loop_start = value,
            0x87 => h.loop_end = value + 1,
            0x88 => h.data_offset = value,
            _ => {}
        }
    }
    if !terminated {
        return Err(AssetError::BadValue("unterminated PT header"));
    }
    Ok(headers)
}

/// Encode interleaved i16 PCM as a RIFF/WAVE file.
pub fn wav_bytes(samples: &[i16], channels: u16, sample_rate: u32) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut out = Vec::with_capacity(44 + data_len as usize);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&channels.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    let byte_rate = sample_rate * channels as u32 * 2;
    out.extend_from_slice(&byte_rate.to_le_bytes());
    out.extend_from_slice(&(channels * 2).to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        out.extend_from_slice(&s.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_short_bank() {
        assert!(parse_bank(&[0u8; 8]).is_err());
    }

    #[test]
    fn wav_header() {
        let w = wav_bytes(&[0, 1, -1], 2, 22050);
        assert_eq!(&w[0..4], b"RIFF");
        assert_eq!(&w[8..12], b"WAVE");
        assert_eq!(w.len(), 44 + 6);
    }
}

// ---------------------------------------------------------------------------
// ASF / SCHl music streams
// ---------------------------------------------------------------------------

const TAG_SCHL: u32 = 0x6C48_4353;
const TAG_SCCL: u32 = 0x6C43_4353;
const TAG_SCDL: u32 = 0x6C44_4353;
const TAG_SCEL: u32 = 0x6C45_4353;

#[derive(Debug, Clone)]
pub struct AsfSection {
    pub header: PtHeader,
    pub blocks: Vec<Vec<u8>>,
}

#[derive(Debug, Clone, Default)]
pub struct AsfStream {
    pub sections: Vec<AsfSection>,
}

/// Parse an `.ASF` (`SCHl`/`SCDl`) music stream.
pub fn parse_asf(bytes: &[u8]) -> Result<AsfStream, AssetError> {
    let mut sections: Vec<AsfSection> = Vec::new();
    let mut pos = 0usize;
    while pos + 8 <= bytes.len() {
        let tag = u32::from_le_bytes(bytes[pos..pos + 4].try_into().unwrap());
        let size = u32::from_le_bytes(bytes[pos + 4..pos + 8].try_into().unwrap()) as usize;
        if size < 8 || pos + size > bytes.len() {
            return Err(AssetError::Truncated);
        }
        let payload = &bytes[pos + 8..pos + size];
        match tag {
            TAG_SCHL => {
                let headers = parse_pt_headers(payload, 0)?;
                sections.push(AsfSection {
                    header: headers.into_iter().next().unwrap_or_default(),
                    blocks: Vec::new(),
                });
            }
            TAG_SCCL => {}
            TAG_SCDL => {
                let section = sections
                    .last_mut()
                    .ok_or(AssetError::BadValue("SCDl before SCHl"))?;
                section.blocks.push(payload.to_vec());
            }
            TAG_SCEL => break,
            _ => break,
        }
        pos += size;
    }
    if sections.is_empty() {
        return Err(AssetError::BadMagic("SCHl"));
    }
    Ok(AsfStream { sections })
}

impl AsfStream {
    /// Decode every section into interleaved PCM. Returns (samples, channels, rate).
    pub fn decode(&self) -> Result<(Vec<i16>, u16, u32), AssetError> {
        let mut out = Vec::new();
        let mut channels = 1u16;
        let mut rate = 22050u32;
        for section in &self.sections {
            channels = section.header.channels.max(1) as u16;
            rate = section.header.sample_rate.max(1);
            for block in &section.blocks {
                decode_asf_block(block, &section.header, &mut out)?;
            }
        }
        Ok((out, channels, rate))
    }
}

fn decode_asf_block(
    payload: &[u8],
    header: &PtHeader,
    out: &mut Vec<i16>,
) -> Result<(), AssetError> {
    if payload.len() < 4 {
        return Err(AssetError::Truncated);
    }
    let frames = u32::from_le_bytes(payload[0..4].try_into().unwrap()) as usize;
    if header.codec == 7 {
        if payload.len() < 12 {
            return Err(AssetError::Truncated);
        }
        let read = |o: usize| i16::from_le_bytes([payload[o], payload[o + 1]]) as i32;
        let (prev_l, prev_r, cur_l, cur_r) = (read(4), read(6), read(8), read(10));
        let mut st = [(cur_l, prev_l), (cur_r, prev_r)];
        let mut cur = 12usize;
        let mut produced = 0usize;
        while produced < frames {
            if cur + 2 > payload.len() {
                return Err(AssetError::Truncated);
            }
            let preds = payload[cur];
            let shifts = payload[cur + 1];
            cur += 2;
            let n = GROUP_FRAMES.min(frames - produced);
            for i in 0..n {
                let packed = *payload.get(cur).ok_or(AssetError::Truncated)?;
                cur += 1;
                for (c, state) in st.iter_mut().enumerate() {
                    let sh = if c == 0 { 4 } else { 0 };
                    let nib = ((packed >> sh) & 0x0F) as i32;
                    let pred = ((preds >> sh) & 0x0F) as i32;
                    let shift = ((shifts >> sh) & 0x0F) as i32;
                    out.push(expand(nib, pred, shift, state));
                }
                let _ = i;
            }
            produced += n;
        }
        Ok(())
    } else {
        let ch = header.channels.max(1) as usize;
        let n = frames * ch;
        let end = 4 + n * 2;
        let raw = payload.get(4..end).ok_or(AssetError::Truncated)?;
        out.extend(
            raw.as_chunks::<2>()
                .0
                .iter()
                .map(|c| i16::from_le_bytes([c[0], c[1]])),
        );
        Ok(())
    }
}
