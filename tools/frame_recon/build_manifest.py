#!/usr/bin/env python3
"""Turn the extracted frame + capture resources into a replay manifest.

The Rust ``frame_replay`` binary deliberately knows nothing about NFS4 formats.
It receives one JSON file with the exact draw order, the pipeline states, the
set -> (image, sampler) table, the push-constant bytes and the 40-byte vertex
ring, and executes it against a Vulkan 1.3 device.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--frame", type=Path, default=Path("build/frame/ready1/frame.json"))
    ap.add_argument("--capture", type=Path, default=Path("build/frame/ready1"))
    ap.add_argument("--buffer", type=Path, default=Path("build/frame/ready1/vertices_1.bin"))
    ap.add_argument("--out", type=Path, default=Path("build/frame/ready1/manifest.json"))
    args = ap.parse_args(argv[1:])

    frame = json.loads(args.frame.read_text())
    raw_sets = json.loads((args.capture / "descriptor_sets.json").read_text())
    push_records = json.loads((args.capture / "push_constants.json").read_text())
    # The stream contains 60-byte records that start with screenSize but are not
    # push constants (clear/viewport blobs).  A real push constant has
    # alphaTestFunc = 8 (ALWAYS) and gamma ~= 0.983; the false records carry
    # the float 1.0 in the alphaTestFunc slot and gamma 0.  39 valid records
    # match the 39 vkCmdPushConstants calls exactly (37 main pass + 2 overlay).
    push_valid = [r for r in push_records if r.get("valid")]
    if len(push_valid) != 39:
        raise SystemExit(f"expected 39 push records, got {len(push_valid)}")

    views = frame["views"]
    images = frame["images"]
    sets = []
    for sid, binds in raw_sets.items():
        if not binds:
            continue
        b = binds[0]
        view = views.get(str(b["resource"]))
        image = view["image"] if view else None
        sets.append({"id": int(sid), "image": image, "sampler": b["sampler"], "view": b["resource"]})

    # Images referenced by the main pass; only those with extracted content.
    used_images = {s["image"] for s in sets if str(s["image"]) in images}
    image_list = []
    for iid in sorted(used_images):
        img = images[str(iid)]
        path = args.capture / "images" / f"{iid:04d}.bin"
        if not path.exists():
            continue
        image_list.append({
            "id": iid,
            "width": img["width"],
            "height": img["height"],
            "mips": img["mips"],
            "format": img["format_name"],
            "file": str(path),
            "bytes": path.stat().st_size,
        })

    pipelines = {}
    for pid, p in frame["pipelines"].items():
        if p["samples"] != 8 and int(pid) != 563:
            continue
        att = p["blend_attachments"][0] if p["blend_attachments"] else None
        pipelines[int(pid)] = {
            "id": int(pid),
            "samples": p["samples"],
            "topology": p["topology"],
            "cull": p["cull_mode"],
            "front": p["front_face"],
            "depth_test": bool(p["depth_test"]),
            "depth_write": bool(p["depth_write"]),
            "depth_compare": p["depth_compare"],
            "depth_bias_enable": bool(p["depth_bias_enable"]),
            "blend": None if att is None else {
                "enable": bool(att["blend_enable"]),
                "src_color": att["src_color"],
                "dst_color": att["dst_color"],
                "color_op": att["color_op"],
                "src_alpha": att["src_alpha"],
                "dst_alpha": att["dst_alpha"],
                "alpha_op": att["alpha_op"],
                "write_mask": att["write_mask"],
            },
        }

    # Push constants: records are in command-stream order.  The first record is
    # the reset the game issues before the first draw, so the i-th
    # vkCmdPushConstants maps to records[i].
    commands = []
    push_index = 0
    push_count = 0
    main_clear = None
    for c in frame["commands"]:
        op = c["op"]
        if op == "begin_render_pass":
            if c["framebuffer"] != 4494:
                break  # only the main pass is replayed for now
            main_clear = c["clear_values"]
            commands.append({"op": "begin", "clear": main_clear})
        elif op == "bind_pipeline":
            if c["pipeline"] in pipelines:
                commands.append({"op": "pipeline", "id": c["pipeline"]})
        elif op == "bind_descriptor_sets":
            if c["sets"]:
                commands.append({"op": "set", "id": c["sets"][0]})
        elif op == "push_constants":
            payload = push_valid[push_index] if push_index < len(push_valid) else None
            push_index += 1
            if payload is not None:
                commands.append({"op": "push", "record": push_index - 1, "raw": payload["raw"]})
                push_count += 1
        elif op == "set_depth_bias":
            commands.append({"op": "depth_bias", "constant": c["constant"],
                             "clamp": c["clamp"], "slope": c["slope"]})
        elif op == "draw":
            commands.append({"op": "draw", "first": c["first_vertex"], "count": c["vertex_count"]})
        elif op == "clear_attachments":
            pass  # depth is cleared by the render pass itself
        # viewport/scissor are full-screen; the replay sets them once
        elif op == "end_render_pass":
            break

    overlay = None
    if len(push_valid) >= 39:
        overlay = {
            "pipeline": 563,
            "set": 569,
            "push": push_valid[38]["raw"],
            "first": 99994,
            "count": 6,
        }

    manifest = {
        "schema": 1,
        "width": 3840,
        "height": 2160,
        "vertices": str(args.buffer),
        "vertex_count": frame["ring"]["width"],
        "stride": 40,
        "clear": main_clear[0]["floats"] if main_clear else [0.6223767, 0.6223767, 0.7810012, 1.0],
        "depth_clear": 1.0,
        "images": image_list,
        "sets": sets,
        "pipelines": list(pipelines.values()),
        "samplers": [{"id": int(k), **v} for k, v in frame["samplers"].items()],
        "push": push_valid,
        "overlay": overlay,
        "commands": commands,
        "shaders": {
            "vertex": "E:/NFS4/drivers/vulkan/shader.vert.spv",
            "fragment": "E:/NFS4/drivers/vulkan/shader.frag.spv",
        },
    }
    args.out.write_text(json.dumps(manifest, indent=1))
    print(json.dumps({
        "images": len(image_list), "sets": len(sets), "pipelines": len(pipelines),
        "commands": len(commands), "push_commands": push_count,
        "push_records": len(push_valid), "clear": manifest["clear"],
    }, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(__import__("sys").argv))
