# THRASH 驱动槽位与指针恢复表

原版允许 **最多 8 个 THRASH 驱动实例**（不同 DLL/后端），运行时通过槽位表恢复
全部函数指针，而不是每次都 `GetProcAddress`。

## 证据

- `0x0055A960`：`FreeLibrary(dword_5C3D18)` → 清空 → `sub_573950()` → `sub_573B40()`；
- `0x00573950`：槽位选择与指针恢复（本节重点）；
- `0x00573B40`：与 573950 成对，负责构建/切换表（待逐行分析）；
- `0x0055A580`：直接 `GetProcAddress` 加载（单驱动路径，之前已分析）。

```c
// 0x573950
if (a1 >= 8) a1 = 0;
dword_5C3D1C = a1;
v1 = 35 * a1;                          // 每个函数指针数组有 8 槽，stride = 35 dwords
dword_5C3D18 = dword_5C3D20[v1];       // HMODULE
dword_9E801C = dword_5C3D24[v1];
...  // 共 22 个指针恢复（见下表）
```

## 恢复的指针（22 项）

| 全局 | 数组 | 对应导出（按 THRASH_API） |
|---|---|---|
| `0x9E7FD4` | `0x5C3D30` | restore |
| `0x9E7FE4` | `0x5C3D34` | selectdisplay |
| `0x9E7FF8` | `0x5C3D38` | setvideomode |
| `0x9E7FB8` | `0x5C3D44` | treset |
| `0x9E7FDC` | `0x5C3D48` | window |
| `0x9E7FF0` | `0x5C3D50` | flushwindow |
| `0x9E7FE0` | `0x5C3D54` | pageflip |
| `0x9E7FE8` | `0x5C3D5C` | sync |
| `0x9E7FCC` | `0x5C3D60` | clip |
| `0x9E7FD8` | `0x5C3D68` | settexture |
| `0x9E7FF4` | `0x5C3D6C` | lockwindow |
| `0x9E7FFC` | `0x5C3D70` | unlockwindow |
| `0x9E7FC0` | `0x5C3D74` | readrect |
| `0x9E7FB4` | `0x5C3D78` | writerect |
| `0x9E7FEC` | `0x5C3D7C` | drawquad |
| `0x9E7FD0` | `0x5C3D80` | drawquadmesh |
| `0x9E7FC4` | `0x5C3D88` | drawtrimesh |
| `0x9E7FBC` | `0x5C3D8C` | drawtristrip |
| `0x9E7FC8` | `0x5C3D94` | drawtri |
| `0x9E7FAC` | `0x5C3D98` | drawlinemesh |
| `0x9E7FA8` | `0x5C3D9C` | drawlinestrip |
| `0x9E7FB0` | `0x5C3DA0` | drawpoint |

## 对 Rust 的意义

- 我们的 `ThrashDriver` 相当于**单槽（slot 0）**实现；`select_display` 目前是 no-op。
- 为保真，可把后端抽象成 `DriverSlot`（trait/枚举）并保留 8 槽语义；
- 槽位表的存在也解释了为什么 `docs/FRAME_LOOP.md` 里 `window(2)`、`setstate(46)` 等
  调用可以跨后端复用：所有后端共享同一套全局指针。
- 绘制入口 `drawtrimesh` 等来自此表，因此“赛道绘制入口”应通过
  `dword_9E7FC4/9E7FC8/9E7FEC` 的调用者回溯（见 DRAW_CHAIN.md）。
