#!/usr/bin/env python3
"""Software preview of the reconstructed frame, before the Vulkan replay.

This rasterises the exact 40-byte vertices from the frame capture with the
extracted textures, the recorded draw order and the recorded blend/depth
states.  It deliberately ignores fog/gamma at first: its job is to prove that
geometry, UVs and the set -> image table are right, not to be the final frame.

Usage::

    python tools/frame_recon/preview.py --width 960 --height 540 \
        --out build/recon/preview.png
"""

from __future__ import annotations

import argparse
import json
import time
from pathlib import Path

import numpy as np
from PIL import Image

VK_COMPARE_OP_NEVER = 0
VK_COMPARE_OP_LESS = 1
VK_COMPARE_OP_EQUAL = 2
VK_COMPARE_OP_LESS_OR_EQUAL = 3
VK_COMPARE_OP_GREATER = 4
VK_COMPARE_OP_NOT_EQUAL = 5
VK_COMPARE_OP_GREATER_OR_EQUAL = 6
VK_COMPARE_OP_ALWAYS = 7

VK_BLEND_FACTOR_ZERO = 0
VK_BLEND_FACTOR_ONE = 1
VK_BLEND_FACTOR_SRC_ALPHA = 6
VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA = 7


def compare(op: int, a: np.ndarray, b: np.ndarray) -> np.ndarray:
    if op == VK_COMPARE_OP_NEVER:
        return np.zeros_like(a, dtype=bool)
    if op == VK_COMPARE_OP_LESS:
        return a < b
    if op == VK_COMPARE_OP_EQUAL:
        return a == b
    if op == VK_COMPARE_OP_LESS_OR_EQUAL:
        return a <= b
    if op == VK_COMPARE_OP_GREATER:
        return a > b
    if op == VK_COMPARE_OP_NOT_EQUAL:
        return a != b
    if op == VK_COMPARE_OP_GREATER_OR_EQUAL:
        return a >= b
    return np.ones_like(a, dtype=bool)


def load_textures(frame: dict, image_dir: Path) -> dict[int, np.ndarray]:
    textures: dict[int, np.ndarray] = {}
    for sid, binds in frame["sets"].items():
        image = binds.get("image")
        if image is None:
            continue
        path = image_dir / f"{image:04d}.png"
        if not path.exists():
            continue
        rgba = np.asarray(Image.open(path).convert("RGBA"), dtype=np.float32) / 255.0
        textures[int(sid)] = rgba
    return textures


def build_sets(frame: dict, capture_dir: Path) -> dict[int, dict]:
    raw = json.loads((capture_dir / "descriptor_sets.json").read_text())
    out = {}
    for sid, binds in raw.items():
        if not binds:
            continue
        b = binds[0]
        out[int(sid)] = {"view": b["resource"], "image": frame["views"][str(b["resource"])]["image"],
                         "sampler": b["sampler"]}
    return out


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--frame", type=Path, default=Path("build/frame/ready1/frame.json"))
    ap.add_argument("--capture", type=Path, default=Path("build/frame/ready1"))
    ap.add_argument("--width", type=int, default=960)
    ap.add_argument("--height", type=int, default=540)
    ap.add_argument("--out", type=Path, default=Path("build/recon/preview.png"))
    ap.add_argument("--max-draws", type=int, default=0)
    ap.add_argument("--perspective", action="store_true", help="use uv_rhw/rhw instead of affine UV")
    ap.add_argument("--buffer", type=Path, default=None, help="override the 4 MB vertex ring")
    args = ap.parse_args(argv[1:])

    frame = json.loads(args.frame.read_text())
    W, H = args.width, args.height
    buffer_path = args.buffer or (args.capture / "buffer.bin")
    vertices = np.frombuffer(buffer_path.read_bytes(), np.uint8)
    vertices = vertices[: frame["ring"]["width"] * 40].reshape(-1, 40)

    sets = build_sets(frame, args.capture)
    frame["sets"] = sets
    textures = load_textures(frame, args.capture / "images")
    print(f"vertices={len(vertices)} sets={len(sets)} textures={len(textures)}")

    pipelines = {int(k): v for k, v in frame["pipelines"].items()}
    push_records = json.loads((args.capture / "push_constants.json").read_text())

    color = np.zeros((H, W, 4), np.float32)
    color[:, :, :3] = (158 / 255, 158 / 255, 199 / 255)
    color[:, :, 3] = 1.0
    depth = np.ones((H, W), np.float32)
    ids = np.full((H, W), -1, np.int32)

    push_index = 0
    cur_set = None
    cur_pipe = None
    draws = 0
    tris = 0
    t0 = time.time()

    for c in frame["commands"]:
        op = c["op"]
        if op == "bind_pipeline":
            cur_pipe = c["pipeline"]
        elif op == "bind_descriptor_sets":
            if c["sets"]:
                cur_set = c["sets"][0]
        elif op == "push_constants":
            push_index += 1
        elif op == "draw":
            if args.max_draws and draws >= args.max_draws:
                break
            draws += 1
            pipe = pipelines[cur_pipe]
            tex = textures.get(cur_set)
            fv, vc = c["first_vertex"], c["vertex_count"]
            if tex is None or fv + vc > len(vertices):
                continue
            v = vertices[fv:fv + vc]
            pos = v[:, :16].view(np.float32).reshape(-1, 4)
            col = v[:, 16:20].copy().view(np.uint32).reshape(-1)
            uvr = v[:, 24:32].view(np.float32).reshape(-1, 2)
            uva = v[:, 32:40].view(np.float32).reshape(-1, 2)
            # BGRA8 -> RGBA floats (format B8G8R8A8_UNORM)
            ch = np.stack([(col >> 16) & 255, (col >> 8) & 255, col & 255, (col >> 24) & 255], axis=1)
            ch = ch.astype(np.float32) / 255.0
            uv = uva
            if args.perspective:
                rhw = pos[:, 3:4]
                uv = uvr / np.maximum(rhw, 1e-8)

            for i in range(vc // 3):
                p = pos[i * 3:i * 3 + 3]
                t = uv[i * 3:i * 3 + 3]
                cc = ch[i * 3:i * 3 + 3]
                # NDC -> framebuffer (vulkan viewport: y down)
                sx = (p[:, 0] * 0.5 + 0.5) * W
                sy = (p[:, 1] * 0.5 + 0.5) * H
                sz = p[:, 2]
                x0, x1 = int(np.floor(sx.min())), int(np.ceil(sx.max()))
                y0, y1 = int(np.floor(sy.min())), int(np.ceil(sy.max()))
                x0 = max(x0, 0); y0 = max(y0, 0)
                x1 = min(x1, W - 1); y1 = min(y1, H - 1)
                if x1 < x0 or y1 < y0:
                    continue
                area = (sx[1] - sx[0]) * (sy[2] - sy[0]) - (sx[2] - sx[0]) * (sy[1] - sy[0])
                if abs(area) < 1e-9:
                    continue
                xs = np.arange(x0, x1 + 1, dtype=np.float32)[None, :]
                ys = np.arange(y0, y1 + 1, dtype=np.float32)[:, None]
                w0 = ((sx[1] - xs) * (sy[2] - ys) - (sx[2] - xs) * (sy[1] - ys)) / area
                w1 = ((sx[2] - xs) * (sy[0] - ys) - (sx[0] - xs) * (sy[2] - ys)) / area
                w2 = 1.0 - w0 - w1
                inside = (w0 >= 0) & (w1 >= 0) & (w2 >= 0)
                if not inside.any():
                    continue
                tris += 1
                z = w0 * sz[0] + w1 * sz[1] + w2 * sz[2]
                # depth bias from the dynamic state (only pipeline 460 enables it)
                z = z + (-1.0 / 32768.0 if pipe.get("depth_bias_enable") else 0.0)
                cmp_ok = compare(pipe["depth_compare"], z, depth[y0:y1 + 1, x0:x1 + 1])
                mask = inside & cmp_ok
                if not mask.any():
                    continue
                u = w0 * t[0, 0] + w1 * t[1, 0] + w2 * t[2, 0]
                vv = w0 * t[0, 1] + w1 * t[1, 1] + w2 * t[2, 1]
                tex_h, tex_w = tex.shape[:2]
                tx = np.clip((u * tex_w).astype(np.int32), 0, tex_w - 1)
                ty = np.clip((vv * tex_h).astype(np.int32), 0, tex_h - 1)
                texel = tex[ty, tx]
                src = texel * np.concatenate([cc.mean(axis=0)[:3], [1.0]])[None, None, :]
                # per-vertex colour is constant across the triangle in practice;
                # use the average to keep the preview fast.
                src[:, :, 3] = texel[:, :, 3] * cc.mean(axis=0)[3]
                dst = color[y0:y1 + 1, x0:x1 + 1]
                if pipe["depth_write"]:
                    depth_view = depth[y0:y1 + 1, x0:x1 + 1]
                    depth_view[mask] = z[mask]
                ids[y0:y1 + 1, x0:x1 + 1][mask] = draws
                att = pipe["blend_attachments"][0] if pipe["blend_attachments"] else None
                if att and att["blend_enable"]:
                    srcf = att["src_color"]
                    dstf = att["dst_color"]
                    sa = src[:, :, 3:4]
                    if srcf == VK_BLEND_FACTOR_SRC_ALPHA:
                        s = src * sa
                    elif srcf == VK_BLEND_FACTOR_ONE:
                        s = src
                    else:
                        s = src * sa
                    if dstf == VK_BLEND_FACTOR_ONE_MINUS_SRC_ALPHA:
                        d = dst * (1.0 - sa)
                    elif dstf == VK_BLEND_FACTOR_ONE:
                        d = dst
                    else:
                        d = dst * (1.0 - sa)
                    blended = s + d
                else:
                    blended = src
                dst[mask] = blended[mask]
                dst[:, :, 3] = np.maximum(dst[:, :, 3], src[:, :, 3])

    print(f"draws={draws} tris={tris} time={time.time() - t0:.1f}s")
    np.save(args.out.with_suffix(".ids.npy"), ids)
    out = (np.clip(color[:, :, :3], 0, 1) * 255).astype(np.uint8)
    args.out.parent.mkdir(parents=True, exist_ok=True)
    Image.fromarray(out, "RGB").save(args.out)
    print("wrote", args.out)
    return 0


if __name__ == "__main__":
    raise SystemExit(main(__import__("sys").argv))
