# 零售取证请求清单（用户操作，A 级证据）

> 目的：把 `docs/ALIGNMENT_SOURCES.md` 里 A 级证据（内存 dump + Vulkan 抓帧）补到
> **和参考同一机位**，这样"逐像素比对"才有意义，并且能一次性拿到被卡住的常量。

一次性做 **3 件事** 即可，全部只读操作，不改游戏文件。

---

## 0. 准备工作（一次）

1. 在零售目录（`E:\NFS4`）新建/编辑 `vulkan.ini`，加一段：

```ini
[DIAG]
Enabled=1
```

> 这是 `vulkana.dll` 自带的诊断通道，会打印每次状态设置，例如
> `[DIAG][STATE 46] GAMMA_CORRECTION = <值>`。这是拿**真实 gamma** 的唯一便宜途径。

2. 准备工具：
   - RenderDoc（已装在 `build/tools/RenderDoc_1.47_64`）
   - `procdump`（Sysinternals）或任务管理器的"创建转储文件"

---

## 1. 把车停到参考机位

参考图是 **HILLS（Celtic Ruins）**，画面特征：**短隧道出口 + 左侧城堡 + 两侧树线**。

我们用于比对的三个机位（HILLS 世界坐标，供你对照位置）：

| 参考 | 位置 (x, y, z) | 朝向 yaw | 俯角 | FOV |
|---|---|---|---|---|
| `uk_tunnel` | −1605.7, 6.3, −213.1 | −2.777 | −0.12 | 62° |
| `uk_hud` | −37.3, 0.1, −476.2 | −1.279 | −0.09 | 62° |
| `uk_road` | 71.4, −4.5, −336.2 | 2.031 | −0.02 | 52° |

**最省事的做法**：开一局 HILLS，**把车停在隧道出口内侧**（能看到洞口、左侧城堡、两侧树），
HUD 完整可见即可。不必精确到坐标——你抓回来我可以按画面特征反推机位。

---

## 2. 抓 Vulkan 帧（RenderDoc）

1. RenderDoc → Launch Application → 选 `E:\NFS4\nfs4.exe`
2. 进入赛道、停好车
3. 按 **F12** 抓一帧
4. 在 RenderDoc 里 **File → Save Capture As** → 存成 `race2.rdc`
5. 把 `race2.rdc` 放到 `build/rdc/`

> 如果能顺手在 RenderDoc 里 **File → Export → Export Capture to XML**（或直接给我 `.rdc`），
> 我这边会自己导。

---

## 3. 抓内存（同一时刻）

车停好后，**不要退出游戏**，直接：

```cmd
procdump -ma nfs4.exe D:\GitHub\nfs4\build\rdc\nfs4.dmp
```

（或用任务管理器 → 右键 `nfs4.exe` → 创建转储文件）

然后关闭游戏，把 `nfs4.dmp` 和 `thrash_vulkan.log` 一起放到 `build/rdc/`。

---

## 4. 抓完交付清单

放到 `build/rdc/` 即可，我会自己读：

| 文件 | 用途 |
|---|---|
| `race2.rdc` | HUD 每个 draw 的管线/绑定/参数 |
| `nfs4.dmp` | HUD 布局表、gamma、雾、环境光等**真实常量** |
| `thrash_vulkan.log` | `[DIAG][STATE n]` 的全部状态值（尤其 46=GAMMA）|
| `vulkan.ini` | 确认 DIAG 段内容 |

---

## 5. 我会从里面取什么（已准备好解析器）

| 目标 | 来源 | 现在卡在哪 |
|---|---|---|
| HUD 布局表（面板 x/y/w/h）| 内存：`sub_4CE720` 装载的 POS 表 | 只能从像素反推，误差 ±2–7 px |
| **gamma（状态 46）** | `thrash_vulkan.log` 的 `[DIAG]` | 现在用拟合的 0.68 |
| 环境光/雾色/雾密度 | 内存 `0x5BA2F0`、`0x7C85EC`、`0x7C85F0` | 已按反编译公式，但缺实际取值 |
| HUD 每个 draw 的贴图与顺序 | `race2.rdc` 的 `vkCmdBindDescriptorSets`/`vkCmdDraw` | 只能看像素 |
| 顶点数据 | `race2.rdc`（RenderDoc 内存里可看 Mesh Viewer）| 现有抓帧的 buffer 全 0 |

---

## 6. 如果只能做一件事

**做第 0 步 + 第 3 步**（开 DIAG、抓内存）。`STATE 46` 一行就能解掉"墙面系统性偏暗"，
而内存 dump 能让我把 HUD 布局从"量像素"升级成"读表"。
