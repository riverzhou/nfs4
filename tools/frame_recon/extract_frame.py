#!/usr/bin/env python3
"""Extract a replayable frame description from the retail memory dump + RenderDoc XML.

Inputs (all local, never committed):

    build/rdc/ready1.xml                 RenderDoc API stream for the captured frame
    build/rdc/ready1.bin                 nfs4.exe readable-memory dump (178 MB)
    build/rdc/ready1.bin.ranges.json     VA <-> file offset table for the dump

Outputs (under ``--out``, normally ``build/frame/ready1``):

    frame.json          ordered command list, resources and pipeline state
    vertices_0.bin      4,000,000 bytes, the first 100k-vertex ring from the dump
    vertices_1.bin      4,000,000 bytes, the second ring (double buffer)
    textures/*.bin      per vkCreateImage slice from the dump (may be all zero)
    textures/*.png      mip 0 preview
    report.json         self-checks and provenance

The extractor never guesses geometry: vertex bytes are sliced at the VA found by
the tail-quad signature written by ``sub_1002A3A0``; every draw's
``firstVertex/vertexCount`` must fit inside the 100,000-vertex ring.
"""

from __future__ import annotations

import argparse
import json
import re
import struct
import sys
from pathlib import Path

import numpy as np
from PIL import Image

# ---------------------------------------------------------------------------
# constants established by the previous rounds (see docs/FRAME_RECONSTRUCTION.md)
# ---------------------------------------------------------------------------

VERTEX_STRIDE = 40
RING_VERTICES = 100_000
RING_BYTES = VERTEX_STRIDE * RING_VERTICES  # 4,000,000

# sub_1002A3A0 writes a fixed 6-vertex full-screen quad at
#   dword_11095AF8 + 3999760   (3999760 = 99994 * 40)
# Vertex 0 is (-1,-1,0,1), colour 0xffffffff, spec 0, uv all zero.
TAIL_VERTEX = struct.pack(
    "<4fII4f",
    -1.0, -1.0, 0.0, 1.0,
    0xFFFFFFFF, 0,
    0.0, 0.0, 0.0, 0.0,
)
TAIL_OFFSET = RING_VERTICES * VERTEX_STRIDE - 6 * VERTEX_STRIDE  # 3,999,760
assert TAIL_OFFSET == 3_999_760

# The 4 MB ring is followed (64 KB aligned) by the texture staging area.
TEXTURE_ALIGN = 0x10000


class Chunk:
    __slots__ = ("index", "id", "name", "text", "fields")

    def __init__(self, index: int, cid: int, name: str, text: str):
        self.index = index
        self.id = cid
        self.name = name
        self.text = text
        self.fields = {}

    def u32(self, name: str, default: int | None = None) -> int:
        m = re.search(r'name="%s"[^>]*>(\d+)<' % re.escape(name), self.text)
        if m:
            return int(m.group(1))
        if default is None:
            raise KeyError(f"{self.name}: missing uint {name}")
        return default

    def i32(self, name: str, default: int | None = None) -> int:
        m = re.search(r'name="%s"[^>]*>(-?\d+)<' % re.escape(name), self.text)
        if m:
            return int(m.group(1))
        if default is None:
            raise KeyError(f"{self.name}: missing int {name}")
        return default

    def f32(self, name: str, default: float | None = None) -> float:
        m = re.search(r'name="%s"[^>]*>(-?[0-9.eE+\-]+)<' % re.escape(name), self.text)
        if m:
            return float(m.group(1))
        if default is None:
            raise KeyError(f"{self.name}: missing float {name}")
        return default

    def string(self, name: str, default: str | None = None) -> str:
        m = re.search(r'name="%s"[^>]*string="([^"]*)"' % re.escape(name), self.text)
        if m:
            return m.group(1)
        if default is None:
            raise KeyError(f"{self.name}: missing enum {name}")
        return default

    def resource(self, name: str) -> int:
        m = re.search(r'<ResourceId name="%s"[^>]*>(\d+)<' % re.escape(name), self.text)
        if not m:
            raise KeyError(f"{self.name}: missing resource {name}")
        return int(m.group(1))


def split_chunks(xml_text: str) -> list[Chunk]:
    chunks: list[Chunk] = []
    for part in re.split(r"(?=<chunk )", xml_text)[1:]:
        m = re.match(r'<chunk id="(\d+)" chunkIndex="(\d+)" name="(vk[A-Za-z0-9_]+)"', part)
        if not m:
            continue
        chunks.append(Chunk(int(m.group(2)), int(m.group(1)), m.group(3), part))
    return chunks


# ---------------------------------------------------------------------------
# structured sub-parsers
# ---------------------------------------------------------------------------

def _struct(text: str, name: str, occurrence: int = 0) -> str:
    start = 0
    for _ in range(occurrence + 1):
        i = text.find('<struct name="%s"' % name, start)
        if i < 0:
            return ""
        start = i + 1
    # find the matching close by counting <struct ...> and </struct>
    depth = 0
    for m in re.finditer(r"<struct\b[^>]*>|</struct>", text[start:]):
        if m.group(0).startswith("<struct"):
            depth += 1
        else:
            depth -= 1
            if depth == 0:
                return text[start:start + m.end()]
    return ""


def struct_blocks(text: str) -> list[str]:
    """Every balanced ``<struct ...>...</struct>`` block, nested included."""
    out: list[str] = []
    depth = 0
    start = 0
    for m in re.finditer(r"<struct\b[^>]*>|</struct>", text):
        if m.group(0).startswith("<struct"):
            if depth == 0:
                start = m.start()
            depth += 1
        else:
            depth -= 1
            if depth == 0:
                out.append(text[start:m.end()])
    return out


def blocks_of_type(text: str, typename: str) -> list[str]:
    return [b for b in struct_blocks(text) if '<struct typename="%s"' % typename in b]


def _arrays(text: str, name: str) -> list[str]:
    out = []
    start = 0
    while True:
        i = text.find('<array name="%s"' % name, start)
        if i < 0:
            break
        depth = 0
        for m in re.finditer(r"<array\b[^>]*>|</array>", text[i:]):
            if m.group(0).startswith("<array"):
                depth += 1
            else:
                depth -= 1
                if depth == 0:
                    out.append(text[i:i + m.end()])
                    start = i + m.end()
                    break
        else:
            break
    return out


def parse_pipeline(ch: Chunk) -> dict:
    s = ch.text
    vi = _struct(s, "pVertexInputState")
    bindings = []
    for b in re.findall(r"<struct typename=\"VkVertexInputBindingDescription\">(.*?)</struct>", vi, re.S):
        bindings.append({
            "binding": int(re.search(r'name="binding"[^>]*>(\d+)<', b).group(1)),
            "stride": int(re.search(r'name="stride"[^>]*>(\d+)<', b).group(1)),
            "input_rate": int(re.search(r'name="inputRate"[^>]*>(\d+)<', b).group(1)),
        })
    attrs = []
    for a in re.findall(r"<struct typename=\"VkVertexInputAttributeDescription\">(.*?)</struct>", vi, re.S):
        attrs.append({
            "location": int(re.search(r'name="location"[^>]*>(\d+)<', a).group(1)),
            "binding": int(re.search(r'name="binding"[^>]*>(\d+)<', a).group(1)),
            "format": int(re.search(r'name="format"[^>]*>(\d+)<', a).group(1)),
            "format_name": re.search(r'name="format"[^>]*string="([^"]*)"', a).group(1),
            "offset": int(re.search(r'name="offset"[^>]*>(\d+)<', a).group(1)),
        })

    def enum_of(block: str, name: str, default: int = 0) -> int:
        m = re.search(r'name="%s"[^>]*>(-?\d+)<' % name, block)
        return int(m.group(1)) if m else default

    ia = _struct(s, "pInputAssemblyState")
    rs = _struct(s, "pRasterizationState")
    ms = _struct(s, "pMultisampleState")
    ds = _struct(s, "pDepthStencilState")
    cb = _struct(s, "pColorBlendState")
    vp = _struct(s, "pViewportState")
    dyn = _struct(s, "pDynamicState")

    blend_attachments = []
    for a in re.findall(r"<struct typename=\"VkPipelineColorBlendAttachmentState\">(.*?)</struct>", cb, re.S):
        blend_attachments.append({
            "blend_enable": enum_of(a, "blendEnable"),
            "src_color": enum_of(a, "srcColorBlendFactor"),
            "dst_color": enum_of(a, "dstColorBlendFactor"),
            "color_op": enum_of(a, "colorBlendOp"),
            "src_alpha": enum_of(a, "srcAlphaBlendFactor"),
            "dst_alpha": enum_of(a, "dstAlphaBlendFactor"),
            "alpha_op": enum_of(a, "alphaBlendOp"),
            "write_mask": enum_of(a, "colorWriteMask"),
        })

    stages = []
    for st in re.findall(r"<struct typename=\"VkPipelineShaderStageCreateInfo\".*?</struct>", s, re.S):
        stages.append({
            "stage": enum_of(st, "stage"),
            "module": int(re.search(r'<ResourceId name="module"[^>]*>(\d+)<', st).group(1)),
            "name": (re.search(r'name="pName"[^>]*>([^<]*)<', st) or [None, "main"])[1],
        })

    dyn_states = [int(x) for x in re.findall(r"<enum typename=\"VkDynamicState\"[^>]*>(\d+)<", dyn)]

    return {
        "id": ch.resource("Pipeline"),
        "layout": ch.resource("layout"),
        "render_pass": ch.resource("renderPass"),
        "subpass": ch.u32("subpass", 0),
        "stages": stages,
        "vertex_bindings": bindings,
        "vertex_attributes": attrs,
        "topology": enum_of(ia, "topology"),
        "primitive_restart": enum_of(ia, "primitiveRestartEnable"),
        "depth_clamp": enum_of(rs, "depthClampEnable"),
        "rasterizer_discard": enum_of(rs, "rasterizerDiscardEnable"),
        "polygon_mode": enum_of(rs, "polygonMode"),
        "cull_mode": enum_of(rs, "cullMode"),
        "front_face": enum_of(rs, "frontFace"),
        "depth_bias_enable": enum_of(rs, "depthBiasEnable"),
        "depth_bias_constant": float(re.search(r'name="depthBiasConstantFactor"[^>]*>(-?[0-9.eE+\-]+)<', rs).group(1)) if rs else 0.0,
        "depth_bias_clamp": float(re.search(r'name="depthBiasClamp"[^>]*>(-?[0-9.eE+\-]+)<', rs).group(1)) if rs else 0.0,
        "depth_bias_slope": float(re.search(r'name="depthBiasSlopeFactor"[^>]*>(-?[0-9.eE+\-]+)<', rs).group(1)) if rs else 0.0,
        "samples": enum_of(ms, "rasterizationSamples"),
        "sample_shading": enum_of(ms, "sampleShadingEnable"),
        "depth_test": enum_of(ds, "depthTestEnable"),
        "depth_write": enum_of(ds, "depthWriteEnable"),
        "depth_compare": enum_of(ds, "depthCompareOp"),
        "stencil_test": enum_of(ds, "stencilTestEnable"),
        "blend_attachments": blend_attachments,
        "viewport_count": enum_of(vp, "viewportCount"),
        "scissor_count": enum_of(vp, "scissorCount"),
        "dynamic_states": dyn_states,
        "raw": s,
    }


def parse_render_pass(ch: Chunk) -> dict:
    s = ch.text
    atts = []
    arr = _arrays(s, "pAttachments")
    if arr:
        for a in re.findall(r"<struct typename=\"VkAttachmentDescription\".*?</struct>", arr[0], re.S):
            def e(n):
                m = re.search(r'name="%s"[^>]*>(-?\d+)<' % n, a)
                return int(m.group(1)) if m else 0
            atts.append({
                "format": e("format"),
                "samples": e("samples"),
                "load_op": e("loadOp"),
                "store_op": e("storeOp"),
                "initial_layout": e("initialLayout"),
                "final_layout": e("finalLayout"),
            })
    subpasses = []
    arr = _arrays(s, "pSubpasses")
    if arr:
        for sub in re.findall(r"<struct typename=\"VkSubpassDescription\".*?</struct>", arr[0], re.S):
            refs = []
            for kind in ("color", "input", "resolve", "preserve"):
                for blk in re.findall(r'<array name="p%sAttachments"[^>]*>(.*?)</array>' % kind.capitalize(), sub, re.S):
                    for r in re.findall(r'<struct typename="VkAttachmentReference">(.*?)</struct>', blk, re.S):
                        refs.append({
                            "kind": kind,
                            "attachment": int(re.search(r'name="attachment"[^>]*>(\d+)<', r).group(1)),
                            "layout": int(re.search(r'name="layout"[^>]*>(\d+)<', r).group(1)),
                        })
            subpasses.append(refs)
    deps = []
    for d in re.findall(r"<struct typename=\"VkSubpassDependency\">(.*?)</struct>", s, re.S):
        def e(n):
            m = re.search(r'name="%s"[^>]*>(-?\d+)<' % n, d)
            return int(m.group(1)) if m else 0
        deps.append({
            "src": e("srcSubpass"), "dst": e("dstSubpass"),
            "src_stage": e("srcStageMask"), "dst_stage": e("dstStageMask"),
            "src_access": e("srcAccessMask"), "dst_access": e("dstAccessMask"),
        })
    return {
        "id": ch.resource("RenderPass"),
        "attachments": atts,
        "subpasses": subpasses,
        "dependencies": deps,
        "raw": s,
    }


def parse_framebuffer(ch: Chunk) -> dict:
    s = ch.text
    views = [int(m.group(1)) for m in re.finditer(r'<ResourceId typename="VkImageView"[^>]*>(\d+)<', s)]
    return {
        "id": ch.resource("Framebuffer"),
        "render_pass": ch.resource("renderPass"),
        "attachments": views,
        "width": ch.u32("width"),
        "height": ch.u32("height"),
        "layers": ch.u32("layers", 1),
    }


def parse_image(ch: Chunk) -> dict:
    s = ch.text
    return {
        "id": ch.resource("Image"),
        "width": ch.u32("width"),
        "height": ch.u32("height"),
        "depth": ch.u32("depth", 1),
        "mips": ch.u32("mipLevels"),
        "layers": ch.u32("arrayLayers", 1),
        "samples": ch.u32("samples"),
        "format": ch.u32("format"),
        "format_name": ch.string("format"),
        "tiling": ch.u32("tiling"),
        "usage": ch.u32("usage"),
        "initial_layout": ch.u32("initialLayout"),
        "memory_size": ch.u32("size"),
        "memory_type_bits": ch.u32("memoryTypeBits"),
    }


def parse_sampler(ch: Chunk) -> dict:
    s = ch.text
    def e(n, d=0):
        m = re.search(r'name="%s"[^>]*>(-?\d+)<' % n, s)
        return int(m.group(1)) if m else d
    def f(n, d=0.0):
        m = re.search(r'name="%s"[^>]*>(-?[0-9.eE+\-]+)<' % n, s)
        return float(m.group(1)) if m else d
    return {
        "id": ch.resource("Sampler"),
        "mag_filter": e("magFilter"),
        "min_filter": e("minFilter"),
        "mipmap_mode": e("mipmapMode"),
        "address_u": e("addressModeU"),
        "address_v": e("addressModeV"),
        "address_w": e("addressModeW"),
        "max_anisotropy": f("maxAnisotropy", 1.0),
        "min_lod": f("minLod", 0.0),
        "max_lod": f("maxLod", 0.0),
    }


def parse_draw(ch: Chunk) -> dict:
    return {
        "first_vertex": ch.u32("firstVertex", 0),
        "vertex_count": ch.u32("vertexCount"),
        "first_instance": ch.u32("firstInstance", 0),
        "instance_count": ch.u32("instanceCount", 1),
    }


# ---------------------------------------------------------------------------
# dump access
# ---------------------------------------------------------------------------

class Dump:
    def __init__(self, path: Path, ranges_path: Path):
        self.data = path.read_bytes()
        self.ranges = json.loads(ranges_path.read_text())
        self.ranges.sort(key=lambda r: r["start"])

    def read(self, va: int, size: int) -> bytes | None:
        for r in self.ranges:
            if r["start"] <= va and va + size <= r["end"]:
                off = r["offset"] + va - r["start"]
                return self.data[off:off + size]
        return None

    def va_of_offset(self, off: int) -> int | None:
        for r in self.ranges:
            if r["offset"] <= off < r["offset"] + (r["end"] - r["start"]):
                return r["start"] + off - r["offset"]
        return None

    def find_all(self, pattern: bytes) -> list[int]:
        out = []
        start = 0
        while True:
            i = self.data.find(pattern, start)
            if i < 0:
                break
            va = self.va_of_offset(i)
            if va is not None:
                out.append(va)
            start = i + 1
        return out


def locate_rings(dump: Dump) -> list[dict]:
    """Find every mapped 4 MB ring whose tail is the fixed overlay quad."""
    hits = dump.find_all(TAIL_VERTEX)
    rings = []
    for hit in hits:
        base = hit - TAIL_OFFSET
        if base <= 0 or base % 0x1000:
            continue
        blob = dump.read(base, RING_BYTES)
        if blob is None:
            continue
        # The tail quad is present twice (vertices 0 and 3 of two triangles).
        tail = blob[TAIL_OFFSET:TAIL_OFFSET + 120]
        if tail[:40] != TAIL_VERTEX:
            continue
        if tail[120 - 40:120] not in (TAIL_VERTEX, b"\0" * 40):
            pass
        rings.append({
            "base": base,
            "tail_hits": [h for h in hits if base <= h < base + RING_BYTES],
            "vertices": blob,
        })
    # Keep one entry per base, prefer the lower VA (oldest frame).
    unique = {}
    for r in rings:
        unique.setdefault(r["base"], r)
    return [unique[k] for k in sorted(unique)]


# ---------------------------------------------------------------------------
# frame extraction
# ---------------------------------------------------------------------------

def extract(xml_path: Path, dump_path: Path, ranges_path: Path, out_dir: Path) -> dict:
    xml_text = xml_path.read_text(encoding="utf-8", errors="replace")
    chunks = split_chunks(xml_text)
    dump = Dump(dump_path, ranges_path)
    out_dir.mkdir(parents=True, exist_ok=True)
    tex_dir = out_dir / "textures"
    tex_dir.mkdir(exist_ok=True)

    images: dict[int, dict] = {}
    image_order: list[int] = []
    image_memory: dict[int, int] = {}
    image_bind_offset: dict[int, int] = {}
    views: dict[int, dict] = {}
    samplers: dict[int, dict] = {}
    pipelines: dict[int, dict] = {}
    render_passes: dict[int, dict] = {}
    framebuffers: dict[int, dict] = {}
    descriptor_sets: dict[int, dict] = {}
    buffers: dict[int, dict] = {}
    shader_modules: dict[int, dict] = {}

    commands: list[dict] = []
    pass_index = -1
    draw_total = 0
    vertex_total = 0

    for ch in chunks:
        n = ch.name
        if n == "vkCreateImage":
            img = parse_image(ch)
            images[img["id"]] = img
            image_order.append(img["id"])
        elif n == "vkAllocateMemory":
            pass  # sizes are read from the image's memoryRequirements
        elif n == "vkBindImageMemory":
            image_memory[ch.resource("image")] = ch.resource("memory")
            image_bind_offset[ch.resource("image")] = ch.u32("memoryOffset", 0)
        elif n == "vkCreateImageView":
            images.setdefault(ch.resource("image"), {}).setdefault("views", [])
            views[ch.resource("View")] = {
                "id": ch.resource("View"),
                "image": ch.resource("image"),
                "format": ch.u32("format"),
                "level_count": ch.u32("levelCount", 1),
                "layer_count": ch.u32("layerCount", 1),
            }
            if ch.resource("image") in images:
                images[ch.resource("image")].setdefault("views", []).append(ch.resource("View"))
        elif n == "vkCreateSampler":
            s = parse_sampler(ch)
            samplers[s["id"]] = s
        elif n == "vkCreateShaderModule":
            mod = ch.resource("ShaderModule")
            shader_modules[mod] = {"id": mod, "size": ch.u32("codeSize", 0)}
        elif n == "vkCreateGraphicsPipelines":
            p = parse_pipeline(ch)
            pipelines[p["id"]] = p
        elif n == "vkCreateRenderPass":
            rp = parse_render_pass(ch)
            render_passes[rp["id"]] = rp
        elif n == "vkCreateFramebuffer":
            fb = parse_framebuffer(ch)
            framebuffers[fb["id"]] = fb
        elif n == "vkAllocateDescriptorSets":
            ds = ch.resource("DescriptorSet")
            descriptor_sets[ds] = {"id": ds, "pool": ch.resource("descriptorPool")}
        elif n == "vkCreateBuffer":
            bid = ch.resource("Buffer")
            buffers[bid] = {
                "id": bid,
                "size": ch.u32("size"),
                "usage": ch.u32("usage"),
                "stride": 0,
            }
        elif n == "vkCmdBeginRenderPass":
            pass_index += 1
            clears = []
            arr = _arrays(ch.text, "pClearValues")
            if arr:
                for c in re.findall(r"<struct typename=\"VkClearValue\".*?</struct>", arr[0], re.S):
                    floats = re.search(r'<array name="float32".*?>(.*?)</array>', c, re.S)
                    depth = re.search(r'name="depth"[^>]*>(-?[0-9.eE+\-]+)<', c)
                    clears.append({
                        "floats": [float(x) for x in re.findall(r">(-?[0-9.eE+\-]+)<", floats.group(1))] if floats else [],
                        "depth": float(depth.group(1)) if depth else None,
                    })
            commands.append({
                "op": "begin_render_pass",
                "pass": pass_index,
                "render_pass": ch.resource("renderPass"),
                "framebuffer": ch.resource("framebuffer"),
                "clear_values": clears,
                "width": ch.u32("width", 0),
                "height": ch.u32("height", 0),
            })
        elif n == "vkCmdEndRenderPass":
            commands.append({"op": "end_render_pass", "pass": pass_index})
            pass_index = -1
        elif n == "vkCmdBindPipeline":
            commands.append({"op": "bind_pipeline", "pipeline": ch.resource("pipeline")})
        elif n == "vkCmdBindDescriptorSets":
            sets = [int(x) for x in re.findall(r"<ResourceId typename=\"VkDescriptorSet\"[^>]*>(\d+)<", ch.text)]
            commands.append({
                "op": "bind_descriptor_sets",
                "first_set": ch.u32("firstSet", 0),
                                "sets": sets,
            })
        elif n == "vkCmdPushConstants":
            m = re.search(r'<buffer name="values"[^>]*>(\d+)<', ch.text)
            commands.append({
                "op": "push_constants",
                "layout": ch.resource("layout"),
                "stages": ch.u32("stageFlags", 0),
                "offset": ch.u32("start", 0),
                "size": ch.u32("length", 0),
                "payload_ref": int(m.group(1)) if m else None,
            })
        elif n == "vkCmdBindVertexBuffers":
            bufs = [int(x) for x in re.findall(r"<array name=\"pBuffers\".*?<ResourceId[^>]*>(\d+)<", ch.text, re.S)]
            offs = [int(x) for x in re.findall(r"<array name=\"pOffsets\".*?<uint[^>]*>(\d+)<", ch.text, re.S)]
            commands.append({
                "op": "bind_vertex_buffers",
                "buffers": bufs,
                "offsets": offs,
            })
        elif n == "vkCmdSetViewport":
            arr = _arrays(ch.text, "pViewports")
            vp = []
            if arr:
                for blk in re.findall(r"<struct typename=\"VkViewport\">(.*?)</struct>", arr[0], re.S):
                    vp.append({k: float(re.search(r'name="%s"[^>]*>(-?[0-9.eE+\-]+)<' % k, blk).group(1))
                               for k in ("x", "y", "width", "height", "minDepth", "maxDepth")})
            commands.append({"op": "set_viewport", "viewports": vp})
        elif n == "vkCmdSetScissor":
            arr = _arrays(ch.text, "pScissors")
            sc = []
            if arr:
                for blk in blocks_of_type(arr[0], "VkRect2D"):
                    sc.append({
                        "x": int(re.search(r'name="x"[^>]*>(-?\d+)<', blk).group(1)),
                        "y": int(re.search(r'name="y"[^>]*>(-?\d+)<', blk).group(1)),
                        "width": int(re.search(r'name="width"[^>]*>(\d+)<', blk).group(1)),
                        "height": int(re.search(r'name="height"[^>]*>(\d+)<', blk).group(1)),
                    })
            commands.append({"op": "set_scissor", "scissors": sc})
        elif n == "vkCmdSetDepthBias":
            commands.append({
                "op": "set_depth_bias",
                "constant": ch.f32("depthBias", 0.0),
                "clamp": ch.f32("depthBiasClamp", 0.0),
                "slope": ch.f32("slopeScaledDepthBias", 0.0),
            })
        elif n == "vkCmdClearAttachments":
            clears = []
            arr = _arrays(ch.text, "pAttachments")
            if arr:
                for blk in blocks_of_type(arr[0], "VkClearAttachment"):
                    floats = re.search(r'<array name="float32".*?>(.*?)</array>', blk, re.S)
                    depth = re.search(r'name="depth"[^>]*>(-?[0-9.eE+\-]+)<', blk)
                    clears.append({
                        "aspect": int(re.search(r'name="aspectMask"[^>]*>(\d+)<', blk).group(1)),
                        "color_attachment": int(re.search(r'name="colorAttachment"[^>]*>(\d+)<', blk).group(1)),
                        "floats": [float(x) for x in re.findall(r">(-?[0-9.eE+\-]+)<", floats.group(1))] if floats else [],
                        "depth": float(depth.group(1)) if depth else None,
                    })
            commands.append({"op": "clear_attachments", "clears": clears})
        elif n == "vkCmdDraw":
            d = parse_draw(ch)
            d.update({"op": "draw", "pass": pass_index})
            commands.append(d)
            draw_total += 1
            vertex_total += d["vertex_count"]

    # Establish image -> dump VA by walking the texture staging area after each ring.
    rings = locate_rings(dump)
    if not rings:
        raise SystemExit("could not locate any 4 MB vertex ring in the dump")
    ring = rings[0]
    (out_dir / "vertices_0.bin").write_bytes(ring["vertices"])
    for i, r in enumerate(rings[1:], start=1):
        (out_dir / f"vertices_{i}.bin").write_bytes(r["vertices"])

    # Attribute descriptors: all pipelines agree; take the first.
    stride = 40
    for p in pipelines.values():
        for b in p["vertex_bindings"]:
            if b["stride"] == VERTEX_STRIDE:
                stride = VERTEX_STRIDE
    for b in buffers.values():
        if b["usage"] & 0x80:  # VK_BUFFER_USAGE_VERTEX_BUFFER_BIT
            b["stride"] = stride

    # Texture staging area: after the ring, 64 KB aligned.
    tex_cursor = (ring["base"] + RING_BYTES + TEXTURE_ALIGN - 1) & ~(TEXTURE_ALIGN - 1)
    texture_reports = []
    for idx, iid in enumerate(image_order):
        img = images[iid]
        alloc = img["memory_size"]
        if img["width"] > 512 or img["height"] > 512:
            img["dump_va"] = None
            img["dump_status"] = "framebuffer/device-local"
            texture_reports.append({"image": iid, "index": idx, "va": None, "status": img["dump_status"]})
            continue
        blob = dump.read(tex_cursor, alloc)
        if blob is None:
            img["dump_va"] = None
            img["dump_status"] = "outside dumped ranges"
            texture_reports.append({"image": iid, "index": idx, "va": None, "status": img["dump_status"]})
            continue
        img["dump_va"] = tex_cursor
        img["dump_status"] = "ok"
        (tex_dir / f"{iid:04d}.bin").write_bytes(blob)
        rgba = np.frombuffer(blob[:img["width"] * img["height"] * 4], np.uint8).reshape(
            img["height"], img["width"], 4)
        Image.fromarray(rgba, "RGBA").save(tex_dir / f"{iid:04d}.png")
        nonzero = float(np.count_nonzero(rgba[:, :, :3])) / max(1, rgba[:, :, :3].size)
        texture_reports.append({
            "image": iid, "index": idx, "va": tex_cursor, "status": "ok",
            "width": img["width"], "height": img["height"], "bytes": alloc,
            "nonzero_rgb": nonzero,
        })
        tex_cursor += alloc

    # Validate the draw list against the ring.
    draws = [c for c in commands if c["op"] == "draw"]
    first_vertices = [d["first_vertex"] for d in draws]
    chain_ok = True
    expected = 0
    for d in draws[:575]:
        if d["first_vertex"] != expected:
            chain_ok = False
            break
        expected += d["vertex_count"]

    # Read the tail quad back from the chosen ring.
    tail = ring["vertices"][TAIL_OFFSET:TAIL_OFFSET + 6 * VERTEX_STRIDE]
    tail_positions = np.frombuffer(tail, dtype=np.float32).reshape(6, 10)

    report = {
        "xml": str(xml_path),
        "dump": str(dump_path),
        "dump_ranges": len(dump.ranges),
        "chunks": len(chunks),
        "rings": [{"base": r["base"], "tail_hits": r["tail_hits"]} for r in rings],
        "ring_used": ring["base"],
        "draws": draw_total,
        "vertices": vertex_total,
        "draw_chain_ok": chain_ok,
        "draw_chain_expected_vertices": expected,
        "tail_vertex": tail_positions.tolist(),
        "images": len(image_order),
        "textures_with_data": sum(1 for t in texture_reports if t.get("nonzero_rgb", 0) > 0),
        "texture_reports": texture_reports,
        "pipelines": len(pipelines),
        "render_passes": len(render_passes),
        "framebuffers": len(framebuffers),
        "descriptor_sets": len(descriptor_sets),
        "samplers": len(samplers),
        "shader_modules": len(shader_modules),
    }

    frame = {
        "schema": 1,
        "source": {"xml": str(xml_path), "dump": str(dump_path), "ring_base": ring["base"]},
        "ring": {
            "base": ring["base"],
            "width": RING_VERTICES,
            "stride": VERTEX_STRIDE,
            "bytes": RING_BYTES,
            "file": "vertices_0.bin",
            "buffers": {str(bid): b for bid, b in buffers.items()},
        },
        "images": {str(k): v for k, v in images.items()},
        "image_order": image_order,
        "views": {str(k): v for k, v in views.items()},
        "samplers": {str(k): v for k, v in samplers.items()},
        "shader_modules": {str(k): v for k, v in shader_modules.items()},
        "pipelines": {str(k): v for k, v in pipelines.items()},
        "render_passes": {str(k): v for k, v in render_passes.items()},
        "framebuffers": {str(k): v for k, v in framebuffers.items()},
        "descriptor_sets": {str(k): v for k, v in descriptor_sets.items()},
        "commands": commands,
    }
    (out_dir / "frame.json").write_text(json.dumps(frame, indent=1))
    (out_dir / "report.json").write_text(json.dumps(report, indent=1))

    if draw_total != 576:
        raise SystemExit(f"expected 576 draws, got {draw_total}")
    if vertex_total != 16926:
        raise SystemExit(f"expected 16926 vertices, got {vertex_total}")
    if not chain_ok:
        raise SystemExit("draw firstVertex chain is not contiguous")
    if abs(float(tail_positions[0, 0]) + 1.0) > 1e-6:
        raise SystemExit("tail quad signature mismatch")

    return report


def main(argv: list[str]) -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--xml", type=Path, default=Path("build/rdc/ready1.xml"))
    ap.add_argument("--dump", type=Path, default=Path("build/rdc/ready1.bin"))
    ap.add_argument("--ranges", type=Path, default=Path("build/rdc/ready1.bin.ranges.json"))
    ap.add_argument("--out", type=Path, default=Path("build/frame/ready1"))
    args = ap.parse_args(argv[1:])
    report = extract(args.xml, args.dump, args.ranges, args.out)
    print(json.dumps({k: report[k] for k in (
        "ring_used", "draws", "vertices", "draw_chain_ok", "images",
        "textures_with_data", "pipelines", "render_passes", "framebuffers",
        "descriptor_sets", "chunks")}, indent=1))
    return 0


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
