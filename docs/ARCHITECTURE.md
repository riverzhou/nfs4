# 架构

本文描述重建引擎的分层、数据流与关键取舍。所有模块名对应
`crates/` 下的真实代码。

## 1. 分层

```
┌────────────────────────────────────────────────────────────────────┐
│ nfs4 (bin)          SDL3 窗口/输入/事件循环/命令行                    │
├────────────────────────────────────────────────────────────────────┤
│ nfs4-engine         相机、场景、CPU 顶点变换、赛道加载、帧循环         │
├───────────────────────────────┬────────────────────────────────────┤
│ nfs4-gfx                      │ nfs4-assets                        │
│  thrash.rs  THRASH ABI 语义   │  fsh.rs   SHPI 纹理                 │
│  renderer.rs Vulkan 1.3 后端  │  frd.rs   TR.FRD 几何               │
│                               │  fce.rs   FCE 车辆/道具网格          │
│                               │  track.rs TR0.QFS + TR.FRD 组装      │
│                               │  audio.rs BNK/ASF（骨架）            │
├───────────────────────────────┴────────────────────────────────────┤
│ nfs4-vfs            BIGF/VIV、QFS、大小写不敏感的游戏目录             │
└────────────────────────────────────────────────────────────────────┘
```

依赖方向单一：上层只依赖下层；`nfs4-assets` 不依赖图形，`nfs4-gfx` 不依赖资源格式。
`nfs4-vfs` 是唯一知道磁盘布局的 crate。

## 2. 渲染路径（忠实于原版）

原版 `nfs4.exe` 在 CPU 上完成世界→视图→投影→屏幕变换，再通过 THRASH 驱动提交
`RVX`（32 字节，等价 `D3DTLVERTEX`）。本引擎保持同一模型：

```
glam 世界坐标
  │  view_projection = perspective_rh(Vulkan) * look_at_rh
  ▼
clip = vp * vec4(world, 1)
  │  ndc = clip.xyz / clip.w
  │  screen.x = (ndc.x*0.5+0.5)*W
  │  screen.y = (0.5+ndc.y*0.5)*H     ← Vulkan NDC y 向下
  │  rhw = 1 / clip.w
  ▼
Rvx { x, y, z, rhw, color, specular, u, v }   // 32 B
  │  thrash.draw_indices(first_vertex, indices, tint)
  ▼
Vulkan: vertex buffer（32 B stride）
  vertex shader: ndc = screen / viewport * 2 - 1; w = 1/rhw
                 gl_Position = (ndc.x*w, ndc.y*w, z*w, w)
  fragment shader: texture (RGBA8) * vertex color * tint
  depth: D32_SFLOAT, LESS_OR_EQUAL；blend: src_alpha / 1-src_alpha
```

为什么不用世界空间 MVP 管线：原版没有场景图，顶点在进入驱动前已经变换；
保持 `Rvx` 让“Vulkan Thrash Driver”同时可作为原版 `nfs4.exe` 的 `d3da.dll` 替代
（32 位 DLL 变体是后续工作），从而能用同一份渲染代码做逐帧对照。

### Vulkan 后端要点（`renderer.rs`）

- **Vulkan 1.3**：实例 `apiVersion=1.3.0`（ash 0.38 头文件 1.3.281）。
- **动态加载**：`ash::Entry::load()`，不链接 `vulkan-1.lib`；SDL3 负责窗口与 surface。
- **交换链**：优先 `B8G8R8A8_UNORM`，`MAILBOX`（否则 `FIFO`），2 帧在飞。
- **描述符**：binding 0 `SAMPLED_IMAGE`、binding 1 `SAMPLER`、binding 2
  `UNIFORM_BUFFER_DYNAMIC`；每 draw 写 32 字节 uniform（viewport+tint），
  dynamic offset 按 `minUniformBufferOffsetAlignment`（≥256）对齐。
- **顶点/索引环**：每帧 64 MiB VB / 16 MiB IB，host-visible coherent，一次性映射；
  `push_vertices` 每帧一次，批次只追加 indices。
- **截图**：`--screenshot` 在 `vkCmdEndRenderPass` 后插入
  `PRESENT_SRC → TRANSFER_SRC → PRESENT_SRC` 屏障与 `vkCmdCopyImageToBuffer`，
  submit 后 `queue_wait_idle` 读回并写 PNG。
- **无 mipmap**：原版 FSH 单 mip；远景摩尔纹属于已知项，后续可生成链。

## 3. 资源加载路径

```
GameData::resolve("DATA/TRACKS/UK/TR0.QFS")
  ├─ QFS? → decompress_qfs → "SHPI" → fsh::parse
  │       entry: code/width/height + 可选 0x2D ARGB1555 调色板附件
  │       → RGBA8 → gfx::alloc_texture → "tr:<index>"
  └─ TR.FRD → frd::parse
          blocks[]: vertices/shading/polygons/objects
          vroad[]:  AI 样条（refPt/normal/forward/right/walls）
  ▼
track::load → 三角化 13 字节多边形（退化四边形=单三角）
            → 主轴向平面 UV（UV_WORLD_SCALE=8）
            → 按 (texture & 0x7FF) 分桶
  ▼
engine::Mesh { vertices, batches }
  └─ 每帧 transform_into → Vec<Rvx> → thrash
```

车辆：`DATA/CARS/<name>/CAR.VIV` → `car.fce`（FCE 网格）+ `carNN.tga`（车漆）
→ 按 `texture_page` 分桶 → `spawn_car` 以 yaw+lift 变换后追加进同一场景。

对象（`XObjChunk`）按类型 2/4（静态）加入网格；类型 3（动画）与 6（特殊物理块）
目前只解析跳过，保留扩展点。

## 4. 线程、确定性与时间

- 当前单线程：事件 → 更新 → 变换 → 提交 → 呈现。
- 后续物理按 OpenNFS 的 NFS4 分层（世界 64 Hz、操控 32 Hz、车轮探测 48 Hz），
  用固定步长累加器与可注入 RNG（Watcom LCG）保证可重放。
- 音频计划放到独立回调线程（SDL3 audio stream），只消费环形缓冲，避免阻塞渲染。

## 5. 后续模块落点

| 能力 | 落点 | 参考 |
|---|---|---|
| THRASH 完整状态面/2D | `nfs4-gfx::thrash` | AZHS `RendererModule.Basic.hxx` |
| 精确赛道 UV | `nfs4-tools` + IDA 反编译绘制路径 | `nfs4.exe` D3D 路径 |
| 车辆物理 | 新 crate `nfs4-sim` | OpenNFS `src/Physics/NFS4/*` |
| AI | `nfs4-sim::ai` | FRD `VRoadBlock` + `SPD*.BIN` |
| 音频混音 | `nfs4-audio` | OpenNFS `MusicLoader`（EA ADPCM） |
| 菜单/本地化 | `nfs4-engine::ui` | `.MNU`/`TEXT.*` |
| 电影 | `nfs4-engine::movie` | `MADk`（未解码） |
