#!/usr/bin/env python3
"""NFS4 (High Stakes) audio: EA sound banks (.BNK), EA music streams (.ASF /
SCHl) and EA ADPCM decoding to WAV.

All values little-endian unless stated.  Implementations below are ports of
LibOpenNFS/Shared/Audio/{EaSoundBank,EaAudioHeader,EaAudioStream,EaAdpcm}.cpp
(themselves derived from the NFS4 reverse-engineering work of Anisimovsky /
Kirmocenskij / Wilen / Juul-Mortensen), re-verified against this install.

BNK ("BNKl" = 0x6C4B4E42)
    +0   u32  magic  0x6C4B4E42  ("BNKl")
    +4   u8   version            2, 4 or 5
    +5   u8   unused
    +6   u16  count              number of sound slots
    +8   ..   (v2: table at 12, v4/v5: table at 20)
    table: u32 relative[n]; the PT header for slot n starts at
           (table + 4*n) + relative[n].  relative == 0 -> empty slot.

PT header (the EA "PT" property block; sits inline in the bank):
    +0   'P','T',0,0
    +4   property stream:  code u8, length u8, payload[length]
          length 0xFF means a 4-byte big-endian extended length follows
          code 0xFF = end of this header set, 0xFE = another variant follows,
          0xFC/0xFD = ignored
    property payloads are BIG-endian integers.
    codes: 0x81 bitsPerSample, 0x82 channels, 0x83 codec,
           0x84 sampleRate,   0x85 sampleFrames, 0x86 loopStart,
           0x87 loopEnd (inclusive), 0x88 dataOffset (absolute in bank)
    codec 0 = PCM (8/16-bit), 7 = EA ADPCM, 9 = MicroTalk

ASF / SCHl (streaming music, e.g. DATA\\AUDIO\\MUSIC\\*.ASF)
    chunk stream of {u32 tag, u32 size} + payload[size-8], tags:
      'SCHl' = header (a PT header block),
      'SCCl' = block count (u32),  'SCDl' = data block,  'SCEl' = end.
    codec 7: 'SCDl' payload = u32 frames, s16 prevL, prevR, curL, curR,
      then per 28-frame group: u8 predictors (hi nibble = L), u8 shifts,
      then 28 bytes of packed nibbles (hi nibble = L channel).
    PCM: 'SCDl' payload = u32 frames + frames*2*2 bytes.

EA ADPCM core (codec 7):
    coef[20] = [0,240,460,392, 0,0,-208,-220, 0,1,3,4, 7,8,10,11, 0,-1,-3,-4]
    residual = nibble * (1 << (20 - shift))
    out = clamp((residual + cur*coef[pred] + prev*coef[pred+4] + 128) >> 8)
    then prev = cur; cur = out.  Mono groups are 15 bytes / 28 frames,
    stereo groups are 30 bytes / 28 frames.
"""
from __future__ import annotations

import array
import os
import struct
import sys
import wave

COEF = [0, 240, 460, 392, 0, 0, -208, -220, 0, 1, 3, 4, 7, 8, 10, 11, 0, -1, -3, -4]
GROUP_FRAMES = 28

TAG_SCHL = 0x6C484353
TAG_SCCL = 0x6C434353
TAG_SCDL = 0x6C444353
TAG_SCEL = 0x6C454353
BNK_MAGIC = 0x6C4B4E42


class AdpcmState:
    __slots__ = ("cur", "prev")

    def __init__(self, cur=0, prev=0):
        self.cur = cur
        self.prev = prev


def expand(nibble: int, predictor: int, shift: int, st: AdpcmState) -> int:
    signed = nibble if nibble < 8 else nibble - 16
    residual = signed * (1 << (20 - shift))
    predicted = residual + st.cur * COEF[predictor] + st.prev * COEF[predictor + 4]
    sample = max(-32768, min(32767, (predicted + 128) >> 8))
    st.prev = st.cur
    st.cur = sample
    return sample


# --------------------------------------------------------------------------
# PT header
# --------------------------------------------------------------------------
class PtHeader:
    def __init__(self):
        self.props = {}
        self.raw = {}
        self.bits = 16
        self.channels = 1
        self.codec = 0
        self.sample_rate = 22050
        self.frames = 0
        self.loop_start = 0
        self.loop_end = 0
        self.data_offset = 0

    def __repr__(self):
        return (f"<PT codec={self.codec} {self.sample_rate}Hz ch={self.channels} "
                f"bits={self.bits} frames={self.frames} data@{self.data_offset} "
                f"loop={self.loop_start}..{self.loop_end}>")


def parse_pt_headers(data: bytes, offset: int = 0):
    d = data
    if d[offset:offset + 2] != b"PT" or d[offset + 2] or d[offset + 3]:
        raise ValueError("expected PT header")
    headers = [PtHeader()]
    cur = offset + 4
    terminated = False
    while cur < len(d):
        code = d[cur]
        cur += 1
        if code == 0xFF:
            terminated = True
            break
        if code == 0xFE:
            headers.append(PtHeader())
            continue
        if code in (0xFC, 0xFD):
            continue
        length = d[cur]
        cur += 1
        if length == 0xFF:
            length = struct.unpack_from(">I", d, cur)[0]
            cur += 4
        payload = d[cur:cur + length]
        cur += length
        h = headers[-1]
        h.raw[code] = payload
        if len(payload) <= 4:
            h.props[code] = int.from_bytes(payload, "big")
        if code == 0x81:
            h.bits = h.props[code]
        elif code == 0x82:
            h.channels = h.props[code]
        elif code == 0x83:
            h.codec = h.props[code]
        elif code == 0x84:
            h.sample_rate = h.props[code]
        elif code == 0x85:
            h.frames = h.props[code]
        elif code == 0x86:
            h.loop_start = h.props[code]
        elif code == 0x87:
            h.loop_end = h.props[code] + 1
        elif code == 0x88:
            h.data_offset = h.props[code]
    if not terminated:
        raise ValueError("unterminated PT header")
    return headers


# --------------------------------------------------------------------------
# BNK
# --------------------------------------------------------------------------
class Bank:
    def __init__(self, path):
        self.path = path
        with open(path, "rb") as fh:
            self.data = d = fh.read()
        if len(d) < 12 or int.from_bytes(d[0:4], "little") != BNK_MAGIC:
            raise ValueError(f"{path}: not a 'BNKl' bank")
        self.version = d[4]
        if self.version not in (2, 4, 5):
            raise ValueError(f"{path}: unsupported bank version {self.version}")
        self.count = int.from_bytes(d[6:8], "little")
        table = 12 if self.version == 2 else 20
        self.slots = []
        self.header_offsets = []
        for slot in range(self.count):
            rel = int.from_bytes(d[table + 4 * slot:table + 4 * slot + 4], "little")
            if not rel:
                self.slots.append([])
                self.header_offsets.append(0)
                continue
            hdr = table + 4 * slot + rel
            self.slots.append(parse_pt_headers(d, hdr))
            self.header_offsets.append(hdr)

    def __repr__(self):
        filled = sum(1 for s in self.slots if s)
        variants = sum(len(s) for s in self.slots)
        return (f"<Bank {os.path.basename(self.path)} v{self.version} "
                f"slots={self.count} filled={filled} variants={variants}>")

    def decode(self, slot, variant=0):
        h = self.slots[slot][variant]
        d = self.data
        if h.codec == 7:
            return self._decode_adpcm(h)
        if h.codec == 0:
            n = h.frames * h.channels
            bps = h.bits // 8
            raw = d[h.data_offset:h.data_offset + n * bps]
            if bps == 1:
                return [((b - 256) if b > 127 else b) * 256 for b in raw[:n]]
            return list(struct.unpack_from("<%dh" % n, raw, 0))
        raise ValueError(f"unsupported codec {h.codec}")

    def _decode_adpcm(self, h):
        d = self.data
        ch = h.channels
        frames = h.frames
        groups = (frames + GROUP_FRAMES - 1) // GROUP_FRAMES
        group_bytes = 15 * ch
        base = h.data_offset
        out = array.array("h", bytes(frames * ch * 2))
        st = [AdpcmState(), AdpcmState()]
        for frame in range(frames):
            g = base + (frame // GROUP_FRAMES) * group_bytes
            w = frame % GROUP_FRAMES
            for c in range(ch):
                if ch == 1:
                    pred = d[g] >> 4
                    shift = d[g] & 15
                    nib = (d[g + 1 + w // 2] >> (0 if w % 2 else 4)) & 15
                else:
                    sh = 4 if c == 0 else 0
                    pred = (d[g] >> sh) & 15
                    shift = (d[g + 1] >> sh) & 15
                    nib = (d[g + 2 + w] >> sh) & 15
                out[frame * ch + c] = expand(nib, pred, shift, st[c])
        return out


# --------------------------------------------------------------------------
# ASF / SCHl
# --------------------------------------------------------------------------
class SchStream:
    def __init__(self, path, offset=0):
        with open(path, "rb") as fh:
            self.data = fh.read()
        self.offset = offset
        self.sections = []
        pos = offset
        while pos + 8 <= len(self.data):
            tag, size = struct.unpack_from("<2I", self.data, pos)
            payload = self.data[pos + 8:pos + size]
            pos += size
            if tag == TAG_SCHL:
                h = parse_pt_headers(payload, 0)[0]
                self.sections.append([h, [], False])
            elif tag == TAG_SCCL:
                pass
            elif tag == TAG_SCDL:
                if not self.sections:
                    raise ValueError("SCDl before SCHl")
                self.sections[-1][1].append(payload)
            elif tag == TAG_SCEL:
                if self.sections:
                    self.sections[-1][2] = True
            else:
                break
        if not self.sections:
            raise ValueError("no SCHl header found")

    @property
    def header(self):
        return self.sections[0][0]

    def decode(self):
        """Return (frames, channels, rate, array('h')) for all sections."""
        out = array.array("h")
        ch = self.header.channels
        rate = self.header.sample_rate
        for h, blocks, done in self.sections:
            ch = h.channels
            rate = h.sample_rate
            for payload in blocks:
                out.extend(self._decode_block(payload, h))
        return ch, rate, out

    @staticmethod
    def _decode_block(payload, h):
        frames = struct.unpack_from("<I", payload, 0)[0]
        if h.codec == 7:
            prev_l, prev_r, cur_l, cur_r = struct.unpack_from("<4h", payload, 4)
            st = [AdpcmState(cur_l, prev_l), AdpcmState(cur_r, prev_r)]
            out = array.array("h", bytes(frames * 2 * 2))
            cur = 12
            for base in range(0, frames, GROUP_FRAMES):
                preds = payload[cur]
                shifts = payload[cur + 1]
                cur += 2
                n = min(GROUP_FRAMES, frames - base)
                for i in range(n):
                    packed = payload[cur]
                    cur += 1
                    for c in range(2):
                        sh = 4 if c == 0 else 0
                        out[(base + i) * 2 + c] = expand(
                            (packed >> sh) & 15, (preds >> sh) & 15, (shifts >> sh) & 15, st[c])
            return out
        # PCM (16-bit interleaved, after a u32 frame count)
        n = frames * h.channels
        return array.array("h", payload[4:4 + n * 2])


def write_wav(path, samples, channels, rate):
    if not isinstance(samples, array.array) or samples.typecode != "h":
        samples = array.array("h", samples)
    with wave.open(path, "wb") as w:
        w.setnchannels(channels)
        w.setsampwidth(2)
        w.setframerate(rate)
        w.writeframes(samples.tobytes())


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        print("usage: audio.py <file.bnk|file.asf> <out.wav> [slot] [variant]")
        return 2
    src, dst = argv[1], argv[2]
    ext = os.path.splitext(src)[1].lower()
    if ext == ".bnk":
        b = Bank(src)
        print(b)
        slot = int(argv[3]) if len(argv) > 3 else next(
            i for i, s in enumerate(b.slots) if s)
        variant = int(argv[4]) if len(argv) > 4 else 0
        h = b.slots[slot][variant]
        print("slot", slot, "variant", variant, h)
        pcm = b.decode(slot, variant)
        write_wav(dst, pcm, h.channels, h.sample_rate)
        print("wrote", dst, len(pcm) // max(1, h.channels), "frames")
        return 0
    s = SchStream(src)
    ch, rate, pcm = s.decode()
    print(f"{src}: {len(s.sections)} section(s), {ch}ch {rate}Hz, "
          f"{len(pcm) // max(1, ch)} frames")
    write_wav(dst, pcm, ch, rate)
    print("wrote", dst)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
