# NFS4 asset-format research prototypes

Throwaway Python 3 tools used to reverse-engineer the NFS4: High Stakes (PC,
1999) asset formats from the retail install at `E:\NFS4`. **These are research
artifacts, not production code.** They are intentionally small, dependency-free
(Pillow only for PNG) and verify themselves by asserting that a parse consumes
the whole file.

The specification they produced lives in
[`docs/ASSET_FORMATS.md`](../../docs/ASSET_FORMATS.md); the confidence matrix is
[`docs/ASSET_FORMATS_STATUS.md`](../../docs/ASSET_FORMATS_STATUS.md).

## Tools

| File | What it does |
|---|---|
| `viv.py` | `BIGF`/`.VIV` reader: `list`, `extract`, `verify` |
| `qfs.py` | EA QFS LZ77 decompressor **and** compressor (round-trip proven) |
| `fsh.py` | FSH texture archive: entries, palettes, PNG export |
| `frd.py` | `TR.FRD` track geometry with an exact end-of-file assertion |
| `track_obj.py` | track -> OBJ + MTL + PNG textures |
| `car_obj.py` | car/prop `FCE` -> OBJ + MTL + PNG (decodes the car TGA) |
| `audio.py` | `BNK` (PCM + EA ADPCM) and `ASF`/`SCHl` music -> WAV |

Set `NFS4_DATA` to override the default game path (`E:\NFS4\DATA`).

## Quick start

```bash
cd D:\GitHub\nfs4\tools\research

python viv.py list    "E:\NFS4\DATA\CARS\B911\CAR.VIV"
python viv.py extract "E:\NFS4\DATA\CARS\B911\CAR.VIV" out/b911_viv
python viv.py verify  "E:\NFS4\DATA\PLAC.VIV"

python fsh.py "E:\NFS4\DATA\GAMEART\PLATE.FSH" out/fsh
python fsh.py "E:\NFS4\DATA\TRACKS\UK\TR0.QFS" out/fsh     # QFS auto-detected

python frd.py      "E:\NFS4\DATA\TRACKS\UK\TR.FRD"
python track_obj.py UK
python car_obj.py   B911

python audio.py "E:\NFS4\DATA\AUDIO\SFX\GEN.BNK"     out/GEN.wav
python audio.py "E:\NFS4\DATA\AUDIO\MUSIC\GAME1.ASF" out/GAME1.wav
```

## Self-check suite

```bash
python audit.py          # runs every structural assertion over the whole install
```

`audit.py` prints one line per format and exits non-zero if any population
regresses. It is the script that produced `RESULTS.txt`.

## Results

`RESULTS.txt` records the exact counts/dimensions/poly counts obtained from the
retail data, so a future refactor can be diffed against it.
