#!/usr/bin/env python3
"""Generate the complete function-level appendix and audit-status data.

Reads the IDA-derived index (tools/research/out/vulkana_audit_index.json),
the export list (re/decompiled/vulkana/exports.md) and the two audit documents,
then writes:
  docs/DRIVER_FUNCTION_APPENDIX.md
  tools/research/out/vulkana_function_audit_status.tsv

The classification is deterministic and intentionally conservative:
* crt            - MSVC CRT/library code outside the driver logic block
* cleanup        - static-destructor cleanup thunks
* cpp_runtime    - MSVC C++ runtime code linked into the tail of .text
* driver_support - container/buffer/allocator helpers used by the driver
* core_driver    - THRASH/Vulkan driver logic (audited or pending)

A driver function is marked as documented only when its exact EA occurs in
docs/DRIVER_AUDIT.md or docs/DRIVER_AUDIT_LEDGER.md; otherwise it remains
explicitly "仅索引（待深入）" so the ledger never overstates audit depth.
"""
from __future__ import annotations

import json
import re
from collections import Counter, defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
IDX = ROOT / "tools" / "research" / "out" / "vulkana_audit_index.json"
EXPORTS_MD = ROOT / "re" / "decompiled" / "vulkana" / "exports.md"
DOCS = [
    ROOT / "docs" / "DRIVER_AUDIT.md",
    ROOT / "docs" / "DRIVER_AUDIT_LEDGER.md",
]
OUT_MD = ROOT / "docs" / "DRIVER_FUNCTION_APPENDIX.md"
OUT_TSV = ROOT / "tools" / "research" / "out" / "vulkana_function_audit_status.tsv"


def load_exports() -> dict[int, list[str]]:
    result: dict[int, list[str]] = defaultdict(list)
    pat = re.compile(r"- `([^`]+)` @ (0x[0-9A-Fa-f]+)")
    for line in EXPORTS_MD.read_text(encoding="utf-8").splitlines():
        m = pat.match(line)
        if not m:
            continue
        ea = int(m.group(2), 16)
        if ea <= 0xFFFFFFFF:
            result[ea].append(m.group(1))
    return result


def load_documented_eas() -> set[int]:
    text = "\n".join(p.read_text(encoding="utf-8") for p in DOCS)
    eas = {int(x, 16) for x in re.findall(r"0x([0-9A-Fa-f]+)", text)}
    eas |= {int(x, 16) for x in re.findall(r"(?<![0-9A-Fa-f])([0-9A-Fa-f]{8})(?![0-9A-Fa-f])", text)}
    return eas


# MSVC STL container / string / iostream / locale helpers that are linked
# between the driver logic blocks.  They were identified by their evidence
# strings and callees in the IDA index (e.g. "iostream stream error",
# "ios_base::badbit set", "bad locale name", "string too long") and by their
# std::vector/std::string call graph.  They are runtime support, not THRASH
# driver logic, so they are classified alongside 0x10040AF0..0x10044265.
RUNTIME_HELPER_EAS = {
    0x10022420, 0x10022460, 0x10022490, 0x100224B0, 0x100224D0,
    0x100224F0, 0x10022520,
    0x10025A30, 0x10025B10, 0x10025BD0, 0x100261E0, 0x10026240,
    0x100262B0, 0x100262C0, 0x100262D0, 0x100263B0, 0x100263C0,
    0x10026570, 0x10026650, 0x100266C0, 0x100267F0,
}
RUNTIME_HELPER_RANGES = [
    (0x10026860, 0x10027300),  # std::iostream / string / locale support
]


def classify(ea: int, category: str) -> str:
    if category == "crt":
        return "crt"
    if category == "driver_cleanup":
        return "cleanup"
    if 0x10044266 <= ea < 0x10044E70:
        return "cpp_runtime"
    if 0x10040AF0 <= ea < 0x10044266:
        return "driver_support"
    if ea in RUNTIME_HELPER_EAS or any(lo <= ea < hi for lo, hi in RUNTIME_HELPER_RANGES):
        return "driver_support"
    return "core_driver"


def subsystem(e: dict, direct_exports: list[str]) -> str:
    if direct_exports:
        return "THRASH ABI 导出"
    text = " ".join(e.get("strings", []))
    low = text.lower()
    checks = [
        ("MAD/影片", ("[nfs4_movie]", "mad ", "movie")),
        ("输入", ("[input]", "dinput", "cursor", "mouse")),
        ("HUD/界面 hook", ("[hud]", "hud", "reflow", "speedometer", "tach", "event_text")),
        ("镜头/投影", ("camera", "projection", "fov", "lens_flare", "perspective")),
        ("时基/节奏", ("[perf]", "pacing", "clock", "cadence", "timing", "qpc")),
        ("窗口/呈现", ("[window]", "swapchain", "present", "fullscreen", "exclusive")),
        ("纹理/图像", ("texture", "tupdate", "talloc", "mip", "upload")),
        ("分辨率/配置", ("[resolution]", "config", "videomode")),
        ("Vulkan/渲染", ("vulkan", " vk", "render", "framebuffer", "pipeline")),
        ("补丁/hook", ("patch", "hook", "probe", "thunk")),
        ("日志/诊断", ("log", "telemetry", "trace")),
    ]
    for name, needles in checks:
        if any(n in low for n in needles):
            return name
    if e.get("category") == "crt":
        return "CRT/系统库"
    if e.get("category") == "driver_cleanup":
        return "静态析构/清理"
    if classify(e["ea"], e["category"]) in ("cpp_runtime", "driver_support"):
        return "C++/容器运行时支持"
    return "未分类驱动辅助"


def short_evidence(e: dict) -> str:
    strings = [s for s in e.get("strings", []) if s]
    if strings:
        s = strings[0].replace("|", "\\|").replace("\n", " ").replace("\r", " ")
        return s[:90]
    callees = [hex(x) for x in e.get("callees", [])[:3]]
    if callees:
        return "call " + ", ".join(callees)
    if e.get("callers"):
        return "caller " + ", ".join(hex(x) for x in e["callers"][:3])
    return ""


def main() -> None:
    entries = json.loads(IDX.read_text(encoding="utf-8"))
    direct = load_exports()
    documented = load_documented_eas()

    rows = []
    counts = Counter()
    pending = []
    for e in sorted(entries, key=lambda x: x["ea"]):
        ea = e["ea"]
        cls = classify(ea, e["category"])
        counts[cls] += 1
        dex = direct.get(ea, [])
        if cls in ("crt", "cleanup", "cpp_runtime"):
            status = "归档（运行时/清理）"
        elif cls == "driver_support":
            status = "归档（运行时支持，随调用者）"
        elif dex:
            status = "Batch1 导出覆盖"
        elif ea in documented:
            status = "正文已审/记录"
        else:
            status = "仅索引（待深入）"
            pending.append((ea, e["name"], subsystem(e, dex), e["size"]))
        rows.append(
            {
                "ea": ea,
                "name": e["name"],
                "size": e["size"],
                "class": cls,
                "exports": ",".join(dex),
                "subsystem": subsystem(e, dex),
                "evidence": short_evidence(e),
                "status": status,
            }
        )

    by_subsystem = Counter(s for _, _, s, _ in pending)
    lines = [
        "# Retail vulkana.dll 函数清单与审计状态（附录）",
        "",
        "> 本文件由 `tools/research/generate_driver_function_appendix.py` 从 IDA 函数索引",
        "> 自动生成，覆盖 `re/decompiled/vulkana/all/` 中全部函数；",
        "> 人工审计结论与差异见 `docs/DRIVER_AUDIT.md`、`docs/DRIVER_AUDIT_LEDGER.md`。",
        "> 位置/大小来自零售 `vulkana.dll` 分析库（image base 0x10000000）。",
        "",
        "## 分类统计",
        "",
        "| 类别 | 数量 | 含义 |",
        "|---|---:|---|",
        f"| core_driver | {counts['core_driver']} | THRASH/Vulkan 驱动逻辑；其中 {len(pending)} 个尚未逐函数深入审计 |",
        f"| driver_support | {counts['driver_support']} | 容器/缓冲/分配器/运行库辅助（由核心驱动调用） |",
        f"| cpp_runtime | {counts['cpp_runtime']} | MSVC C++ 运行库代码（异常/字符串/STL 支撑） |",
        f"| crt | {counts['crt']} | MSVC CRT/系统库函数与初始化/静态析构注册 |",
        f"| cleanup | {counts['cleanup']} | 静态析构/清理 thunk |",
        "",
        "## 覆盖说明",
        "",
        "- 直接导出：`re/decompiled/vulkana/exports.md` 中 48 个 `_THRASH_*` ABI 导出、",
        "  `NFS4_GetFrameProbeStats` 和 `DllEntryPoint` 均已被 Batch 1 覆盖（地址见正文）。",
        "- `核心驱动`：若 EA 出现在 `DRIVER_AUDIT.md` 或 `DRIVER_AUDIT_LEDGER.md` 中，",
        "  标记为“正文已审/记录”或“Batch1 导出覆盖”；否则明确标为",
        "  “仅索引（待深入）”，不把索引存在当成已深审。",
        "- `driver_support`/`cpp_runtime`/`crt`/`cleanup` 为运行时/编译器支撑代码；",
        "  它们不直接实现 THRASH ABI，但容器/缓冲相关行为随调用者审计。",
        "",
        "## 待深入的核心驱动函数分布",
        "",
        "| 子系统（按字符串/导出推断） | 函数数 |",
        "|---|---:|",
    ]
    for name, n in by_subsystem.most_common():
        lines.append(f"| {name} | {n} |")
    lines += [
        "",
        f"合计待深入：**{len(pending)}** 个；完整清单见下表的状态列。",
        "",
        "## 全部函数（按 EA 排序）",
        "",
        "| EA | 函数 | 大小 | 类别 | 直接导出 | 子系统/证据 | 审计状态 |",
        "|---|---|---:|---|---|---|---|",
    ]
    for r in rows:
        lines.append(
            "| 0x{ea:X} | {name} | {size} | {cls} | {exports} | {subsystem}"
            "{evidence_sep}{evidence} | {status} |".format(
                ea=r["ea"],
                name=r["name"],
                size=r["size"],
                cls=r["class"],
                exports=r["exports"],
                subsystem=r["subsystem"],
                evidence_sep=" — " if r["evidence"] else "",
                evidence=r["evidence"],
                status=r["status"],
            )
        )
    OUT_MD.write_text("\n".join(lines) + "\n", encoding="utf-8")

    header = ["ea", "name", "size", "class", "direct_exports", "subsystem", "status", "evidence"]
    tsv = ["\t".join(header)]
    for r in rows:
        tsv.append(
            "\t".join(
                [
                    f"0x{r['ea']:X}",
                    r["name"],
                    str(r["size"]),
                    r["class"],
                    r["exports"],
                    r["subsystem"],
                    r["status"],
                    r["evidence"],
                ]
            )
        )
    OUT_TSV.write_text("\n".join(tsv) + "\n", encoding="utf-8")
    print("wrote", OUT_MD.relative_to(ROOT))
    print("wrote", OUT_TSV.relative_to(ROOT))
    print("classes", dict(counts), "pending", len(pending))


if __name__ == "__main__":
    main()
