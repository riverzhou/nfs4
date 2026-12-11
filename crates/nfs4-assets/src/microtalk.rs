//! EA MicroTalk (BNK codec 9) decoder.
//!
//! Frame = 432 mono samples of 12th-order LPC (RELP / multipulse excitation),
//! bit-packed LSB-first. Algorithm follows the publicly documented EA `UTK`
//! decoder (see `docs/AUDIO.md` and the vgmstream `ea_mt_decoder.c` /
//! `utkdec.c` reference, ISC); this is an independent Rust implementation.

#![allow(clippy::needless_range_loop)]

use crate::AssetError;

const FRAME_SAMPLES: usize = 432;

const RC_TABLE: [f32; 64] = [
    0.0, -0.996776, -0.990327, -0.983879, -0.977431, -0.970982, -0.964534, -0.958085, -0.951637,
    -0.930754, -0.904960, -0.879167, -0.853373, -0.827579, -0.801786, -0.775992, -0.750198,
    -0.724405, -0.698611, -0.670635, -0.619048, -0.567460, -0.515873, -0.464286, -0.412698,
    -0.361111, -0.309524, -0.257937, -0.206349, -0.154762, -0.103175, -0.051587, 0.0, 0.051587,
    0.103175, 0.154762, 0.206349, 0.257937, 0.309524, 0.361111, 0.412698, 0.464286, 0.515873,
    0.567460, 0.619048, 0.670635, 0.698611, 0.724405, 0.750198, 0.775992, 0.801786, 0.827579,
    0.853373, 0.879167, 0.904960, 0.930754, 0.951637, 0.958085, 0.964534, 0.970982, 0.977431,
    0.983879, 0.990327, 0.996776,
];

#[rustfmt::skip]
const CODEBOOKS: [[u8; 256]; 2] = [
    [
        4,6,5,9, 4,6,5,13, 4,6,5,10, 4,6,5,17, 4,6,5,9, 4,6,5,14, 4,6,5,10, 4,6,5,21,
        4,6,5,9, 4,6,5,13, 4,6,5,10, 4,6,5,18, 4,6,5,9, 4,6,5,14, 4,6,5,10, 4,6,5,25,
        4,6,5,9, 4,6,5,13, 4,6,5,10, 4,6,5,17, 4,6,5,9, 4,6,5,14, 4,6,5,10, 4,6,5,22,
        4,6,5,9, 4,6,5,13, 4,6,5,10, 4,6,5,18, 4,6,5,9, 4,6,5,14, 4,6,5,10, 4,6,5,0,
        4,6,5,9, 4,6,5,13, 4,6,5,10, 4,6,5,17, 4,6,5,9, 4,6,5,14, 4,6,5,10, 4,6,5,21,
        4,6,5,9, 4,6,5,13, 4,6,5,10, 4,6,5,18, 4,6,5,9, 4,6,5,14, 4,6,5,10, 4,6,5,26,
        4,6,5,9, 4,6,5,13, 4,6,5,10, 4,6,5,17, 4,6,5,9, 4,6,5,14, 4,6,5,10, 4,6,5,22,
        4,6,5,9, 4,6,5,13, 4,6,5,10, 4,6,5,18, 4,6,5,9, 4,6,5,14, 4,6,5,10, 4,6,5,2,
    ],
    [
        4,11,7,15, 4,12,8,19, 4,11,7,16, 4,12,8,23, 4,11,7,15, 4,12,8,20, 4,11,7,16, 4,12,8,27,
        4,11,7,15, 4,12,8,19, 4,11,7,16, 4,12,8,24, 4,11,7,15, 4,12,8,20, 4,11,7,16, 4,12,8,1,
        4,11,7,15, 4,12,8,19, 4,11,7,16, 4,12,8,23, 4,11,7,15, 4,12,8,20, 4,11,7,16, 4,12,8,28,
        4,11,7,15, 4,12,8,19, 4,11,7,16, 4,12,8,24, 4,11,7,15, 4,12,8,20, 4,11,7,16, 4,12,8,3,
        4,11,7,15, 4,12,8,19, 4,11,7,16, 4,12,8,23, 4,11,7,15, 4,12,8,20, 4,11,7,16, 4,12,8,27,
        4,11,7,15, 4,12,8,19, 4,11,7,16, 4,12,8,24, 4,11,7,15, 4,12,8,20, 4,11,7,16, 4,12,8,1,
        4,11,7,15, 4,12,8,19, 4,11,7,16, 4,12,8,23, 4,11,7,15, 4,12,8,20, 4,11,7,16, 4,12,8,28,
        4,11,7,15, 4,12,8,19, 4,11,7,16, 4,12,8,24, 4,11,7,15, 4,12,8,20, 4,11,7,16, 4,12,8,3,
    ],
];

/// `(next_model, code_size, pulse_value)` for the 29 excitation commands.
const COMMANDS: [(u8, u8, f32); 29] = [
    (1, 8, 0.0),
    (1, 7, 0.0),
    (0, 8, 0.0),
    (0, 7, 0.0),
    (0, 2, 0.0),
    (0, 2, -1.0),
    (0, 2, 1.0),
    (0, 3, -1.0),
    (0, 3, 1.0),
    (1, 4, -2.0),
    (1, 4, 2.0),
    (1, 3, -2.0),
    (1, 3, 2.0),
    (1, 5, -3.0),
    (1, 5, 3.0),
    (1, 4, -3.0),
    (1, 4, 3.0),
    (1, 6, -4.0),
    (1, 6, 4.0),
    (1, 5, -4.0),
    (1, 5, 4.0),
    (1, 7, -5.0),
    (1, 7, 5.0),
    (1, 6, -5.0),
    (1, 6, 5.0),
    (1, 8, -6.0),
    (1, 8, 6.0),
    (1, 7, -6.0),
    (1, 7, 6.0),
];

pub(crate) struct Bits<'a> {
    data: &'a [u8],
    pos: usize,
    value: u32,
    count: u32,
}

impl<'a> Bits<'a> {
    fn new(data: &'a [u8]) -> Self {
        Self {
            data,
            pos: 0,
            value: 0,
            count: 0,
        }
    }

    fn byte(&mut self) -> u8 {
        let b = self.data.get(self.pos).copied().unwrap_or(0);
        self.pos += 1;
        b
    }

    fn init(&mut self) {
        if self.count == 0 {
            self.value = self.byte() as u32;
            self.count = 8;
        }
    }

    fn peek(&mut self, n: u32) -> u8 {
        let mask = (1u32 << n) - 1;
        (self.value & mask) as u8
    }

    fn read(&mut self, n: u32) -> u8 {
        let mask = (1u32 << n) - 1;
        let ret = (self.value & mask) as u8;
        self.value >>= n;
        self.count = self.count.saturating_sub(n);
        if self.count < 8 {
            self.value |= (self.byte() as u32) << self.count;
            self.count += 8;
        }
        ret
    }

    fn skip(&mut self, n: u32) {
        self.read(n);
    }
}

/// Decoder state, one per stream.
pub struct MicroTalk {
    fixed_gains: [f32; 64],
    multipulse_threshold: i32,
    rc_data: [f32; 12],
    synth_history: [f32; 12],
    subframes: [f32; 324 + 432],
    reduced_bandwidth: bool,
    parsed_header: bool,
}

impl Default for MicroTalk {
    fn default() -> Self {
        Self {
            fixed_gains: [0.0; 64],
            multipulse_threshold: 0,
            rc_data: [0.0; 12],
            synth_history: [0.0; 12],
            subframes: [0.0; 324 + 432],
            reduced_bandwidth: false,
            parsed_header: false,
        }
    }
}

impl MicroTalk {
    pub fn new() -> Self {
        Self::default()
    }

    fn parse_header(&mut self, br: &mut Bits<'_>) {
        self.reduced_bandwidth = br.read(1) == 1;
        let base_thre = br.read(4) as i32;
        let base_gain = br.read(4) as i32;
        let base_mult = br.read(6) as i32;
        self.multipulse_threshold = 32 - base_thre;
        self.fixed_gains[0] = 8.0 * (1 + base_gain) as f32;
        let mult = 1.04 + base_mult as f32 * 0.001;
        for i in 1..64 {
            self.fixed_gains[i] = self.fixed_gains[i - 1] * mult;
        }
    }

    fn decode_excitation(
        &mut self,
        br: &mut Bits<'_>,
        multipulse: bool,
        out: &mut [f32],
        stride: usize,
    ) {
        let mut i = 0usize;
        if multipulse {
            let mut model = 0usize;
            while i < 108 {
                let huffman = br.peek(8) as usize;
                let cmd = CODEBOOKS[model][huffman] as usize;
                model = COMMANDS[cmd].0 as usize;
                br.skip(COMMANDS[cmd].1 as u32);
                if cmd > 3 {
                    out[i] = COMMANDS[cmd].2;
                    i += stride;
                } else if cmd > 1 {
                    let mut count = 7 + br.read(6) as usize;
                    if i + count * stride > 108 {
                        count = (108 - i) / stride;
                    }
                    for _ in 0..count {
                        if i >= out.len() {
                            break;
                        }
                        out[i] = 0.0;
                        i += stride;
                    }
                } else {
                    let mut x = 7i32;
                    while br.read(1) == 1 {
                        x += 1;
                    }
                    if br.read(1) == 0 {
                        x = -x;
                    }
                    out[i] = x as f32;
                    i += stride;
                }
            }
        } else {
            while i < 108 {
                let huffman = br.peek(2);
                let (val, bits) = match huffman {
                    0 | 2 => (0.0, 1u32),
                    1 => (-2.0, 2),
                    _ => (2.0, 2),
                };
                br.skip(bits);
                out[i] = val;
                i += stride;
            }
        }
    }

    pub(crate) fn decode_frame(
        &mut self,
        br: &mut Bits<'_>,
    ) -> Result<[i16; FRAME_SAMPLES], AssetError> {
        br.init();
        if !self.parsed_header {
            self.parse_header(br);
            self.parsed_header = true;
        }

        let mut multipulse = false;
        let mut rc_delta = [0.0f32; 12];
        for i in 0..12 {
            let idx = if i == 0 {
                let v = br.read(6) as i32;
                if v < self.multipulse_threshold {
                    multipulse = true;
                }
                v as usize
            } else if i < 4 {
                br.read(6) as usize
            } else {
                16 + br.read(5) as usize
            };
            if idx >= 64 {
                return Err(AssetError::BadValue("MicroTalk reflection index"));
            }
            rc_delta[i] = (RC_TABLE[idx] - self.rc_data[i]) * 0.25;
        }

        let mut excitation = [0.0f32; 5 + 108 + 5];
        for sf in 0..4 {
            let pitch_lag = br.read(8) as usize;
            let pitch_value = br.read(4) as f32;
            let gain_index = br.read(6) as usize;
            let pitch_gain = pitch_value / 15.0;
            let mut fixed_gain = self.fixed_gains.get(gain_index).copied().unwrap_or(0.0);

            if !self.reduced_bandwidth {
                self.decode_excitation(br, multipulse, &mut excitation[5..], 1);
            } else {
                let align = br.read(1) as usize;
                let zero_flag = br.read(1) != 0;
                self.decode_excitation(br, multipulse, &mut excitation[5 + align..], 2);
                if zero_flag {
                    for j in 0..54 {
                        excitation[5 + (1 - align) + 2 * j] = 0.0;
                    }
                } else {
                    excitation[..5].fill(0.0);
                    let end = 5 + 108;
                    excitation[end..].fill(0.0);
                    interpolate_rest(&mut excitation, 5 + (1 - align));
                    fixed_gain *= 0.5;
                }
            }

            for j in 0..108 {
                let mut idx = 108 * sf + 216 - pitch_lag + j;
                if idx >= self.subframes.len() {
                    idx = self.subframes.len() - 1;
                }
                let tmp1 = fixed_gain * excitation[5 + j];
                let tmp2 = pitch_gain * self.subframes[idx];
                self.subframes[324 + 108 * sf + j] = tmp1 + tmp2;
            }
        }

        self.subframes.copy_within(324 + 108..324 + 108 + 324, 0);

        for i in 0..4 {
            for j in 0..12 {
                self.rc_data[j] += rc_delta[j];
            }
            if i < 3 {
                self.lp_synthesis(12 * i, 1);
            } else {
                for b in 0..33 {
                    self.lp_synthesis(12 * i + 12 * b, 1);
                }
            }
        }

        let mut out = [0i16; FRAME_SAMPLES];
        for (i, slot) in out.iter_mut().enumerate() {
            *slot = self.subframes[324 + i].clamp(-32768.0, 32767.0).round() as i16;
        }
        Ok(out)
    }

    /// `filter`: 12th-order LPC synthesis over `blocks * 12` samples.
    fn lp_synthesis(&mut self, offset: usize, blocks: usize) {
        let mut lpc = [0.0f32; 12];
        rc_to_lpc(&self.rc_data, &mut lpc);
        let mut ptr = offset;
        for _ in 0..blocks {
            for j in 0..12 {
                let mut x = self.subframes[324 + ptr];
                for k in 0..j {
                    x += lpc[k] * self.synth_history[k + 12 - j];
                }
                for k in j..12 {
                    x += lpc[k] * self.synth_history[k - j];
                }
                self.synth_history[11 - j] = x;
                self.subframes[324 + ptr] = x;
                ptr += 1;
            }
        }
    }
}

fn rc_to_lpc(rc: &[f32; 12], lpc: &mut [f32; 12]) {
    let mut tmp1 = [0.0f32; 12];
    let mut tmp2 = [0.0f32; 12];
    tmp2[1..12].copy_from_slice(&rc[..11]);
    tmp2[0] = 1.0;
    for i in 0..12 {
        let mut x = -(rc[11] * tmp2[11]);
        for j in (0..11).rev() {
            x -= rc[j] * tmp2[j];
            tmp2[j + 1] = x * rc[j] + tmp2[j];
        }
        tmp2[0] = x;
        tmp1[i] = x;
        for j in 0..i {
            x -= tmp1[i - 1 - j] * lpc[j];
        }
        lpc[i] = x;
    }
}

fn interpolate_rest(excitation: &mut [f32], base: usize) {
    for i in (0..108).step_by(2) {
        let idx = base + i;
        let tmp1 = (excitation[idx - 5] + excitation[idx + 5]) * 0.01803268;
        let tmp2 = (excitation[idx - 3] + excitation[idx + 3]) * 0.11459156;
        let tmp3 = (excitation[idx - 1] + excitation[idx + 1]) * 0.59738597;
        excitation[idx] = tmp1 - tmp2 + tmp3;
    }
}

/// Decode a complete MicroTalk stream (432 mono samples per frame).
pub fn decode(data: &[u8], total_samples: usize, channels: u16) -> Result<Vec<i16>, AssetError> {
    let frames = total_samples.div_ceil(FRAME_SAMPLES);
    let mut state = MicroTalk::new();
    let mut br = Bits::new(data);
    let mut pcm = Vec::with_capacity(frames * FRAME_SAMPLES);
    for _ in 0..frames {
        if br.pos >= data.len() {
            break;
        }
        let frame = state.decode_frame(&mut br)?;
        pcm.extend_from_slice(&frame);
    }
    pcm.truncate(total_samples);
    if channels == 2 {
        let mut out = Vec::with_capacity(pcm.len() * 2);
        for s in pcm {
            out.push(s);
            out.push(s);
        }
        return Ok(out);
    }
    Ok(pcm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_silence_without_panicking() {
        let data = [0u8; 64];
        let pcm = decode(&data, FRAME_SAMPLES, 1).unwrap();
        assert_eq!(pcm.len(), FRAME_SAMPLES);
        assert!(pcm.iter().all(|&s| s.abs() < 4000));
    }

    #[test]
    fn truncated_stream_stops_cleanly() {
        let pcm = decode(&[], FRAME_SAMPLES, 1).unwrap();
        assert!(pcm.is_empty());
    }
}
