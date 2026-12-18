#!/usr/bin/env bash
# 阶段 1 一条命令：完整进程 dump -> JSON + BIN/PNG，带 sha256 校验清单。
#
#   bash scripts/extract_memory_dump.sh build/rdc/pairfinal.full.bin \
#        build/recon/extracted/pairfinal_phase1
#
# 只读输入 dump；输出目录（默认 build/...，gitignored）全部可重建：
#   overview.json        地址空间 ranges / modules / 内嵌 NFS4MEMJ / NFS4GST1
#   state.json           语义状态：44 scalars + 8 Racer + CameraPose（numbers only）
#   journal/             NFS4MEMJ -> manifest/events/baseline/stream.bin/220 纹理 PNG
#   extract_manifest.json 每个产物的 sha256、字节数、关键计数 + 输入 dump 摘要
set -euo pipefail
cd "$(dirname "$0")/.."

DUMP="${1:-build/rdc/pairfinal.full.bin}"
OUT="${2:-build/recon/extracted/pairfinal_phase1}"
if [ ! -f "$DUMP" ]; then
  echo "missing dump: $DUMP" >&2
  exit 2
fi
mkdir -p "$OUT/journal"

cargo run -q -p nfs4-tools --bin dump_overview -- "$DUMP" --out "$OUT/overview.json"
cargo run -q -p nfs4-tools --bin dump_state -- "$DUMP" --out "$OUT/state.json"
cargo run -q -p nfs4-tools --bin journal_extract -- "$DUMP" --out-dir "$OUT/journal"

python - "$DUMP" "$OUT" <<'PY'
import hashlib, json, os, sys

dump, out = sys.argv[1], sys.argv[2]

def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()

def load(rel):
    with open(os.path.join(out, rel), encoding="utf-8") as f:
        return json.load(f)

overview = load("overview.json")
state = load("state.json")
journal = load(os.path.join("journal", "manifest.json"))

files = []
for root, _, names in os.walk(out):
    for name in names:
        p = os.path.join(root, name)
        rel = os.path.relpath(p, out).replace(os.sep, "/")
        if rel == "extract_manifest.json":
            continue
        files.append({"path": rel, "bytes": os.path.getsize(p), "sha256": sha(p)})
files.sort(key=lambda x: x["path"])

# 关键不变量（防止静默解析到别的帧/空产物）；不对数字做“调参”。
assert journal["frame"] == 1455, journal["frame"]
assert journal["draws"]["count"] == 7404, journal["draws"]
assert journal["draws"]["vertices"] == 25404, journal["draws"]
assert len(journal["textures"]["files"]) == 220, len(journal["textures"]["files"])
assert len(state["scalars"]) == 44, len(state["scalars"])
assert len(state["arrays"]["sky.palette"]) == 17
assert state["arrays"]["sky.palette"][0] == "0x00A0A0C8"
assert len(state["arrays"]["sky.ring"]) == 16
assert len(state["arrays"]["sky.band_scale"]) == 16

manifest = {
    "schema": 1,
    "tool": "scripts/extract_memory_dump.sh",
    "input": {
        "path": dump.replace(os.sep, "/"),
        "bytes": os.path.getsize(dump),
        "sha256": sha(dump),
    },
    "counts": {
        "dump_bytes": overview.get("bytes"),
        "ranges": overview["ranges"],
        "modules": overview["modules"],
        "scalars": len(state["scalars"]),
        "arrays": len(state["arrays"]),
        "sky_palette": len(state["arrays"]["sky.palette"]),
        "racers": len(state["instances"]["racers"]),
        "journal_events": journal["events_total"],
        "draws": journal["draws"]["count"],
        "vertices": journal["draws"]["vertices"],
        "indices": journal["draws"]["indices"],
        "textures": len(journal["textures"]["files"]),
        "stream_bytes": journal["stream_bin"]["bytes"],
    },
    "artifacts": files,
    "total_artifact_bytes": sum(f["bytes"] for f in files),
}
with open(os.path.join(out, "extract_manifest.json"), "w", encoding="utf-8", newline="\n") as f:
    json.dump(manifest, f, indent=2, ensure_ascii=False)
    f.write("\n")
print(json.dumps(manifest["counts"], indent=2))
print(f"artifacts: {len(files)} files, {manifest['total_artifact_bytes']} bytes")
PY
