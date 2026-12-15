
## 调试开关清单（R409 整理，274 个中的诊断类）

按用途分组。`--screenshot` + `RUST_LOG=info` 配合使用。

### 定位/反查

- `NFS4_PROBE=x,y` —— **按屏幕坐标反查命中的三角形与其贴图名**（R407 靠它定位 WEL4 墙）
- `NFS4_TEX_ID` —— 按贴图 ID 着色（配合 `RUST_LOG=info` 输出 `texid N NAME`）
- `NFS4_SRC_ID`
- `NFS4_SKIP_TEX=NAME` —— 跳过指定贴图的批次
- `NFS4_ONLY_TEX=NAME` —— 只画指定贴图
- `NFS4_SKIP_SRC`
- `NFS4_TRACK_CHUNKS`
- `NFS4_CAM_ARC=弧长` —— **沿赛道摆放相机**（R369 靠它找到真隧道）
- `NFS4_CAM_ARC`
- `NFS4_DUMP_BATCHES`
- `NFS4_DUMP_TEX_NAMES`
- `NFS4_BATCH_STATS`

### 隧道

- `NFS4_TUNNEL_PROBE`
- `NFS4_TUNNEL_ROOFS`
- `NFS4_FORCE_TUNNEL`

### 植被

- `NFS4_FOLIAGE_STATS` —— 打印每张植被卡的尺寸与是否 billboard
- `NFS4_FOLIAGE_STATS`
- `NFS4_BILLBOARD_NEAR`
- `NFS4_BILLBOARD_COUNT`
- `NFS4_TREE_SCALE`

### 光照/雾

- `NFS4_NO_FOG`
- `NFS4_FOG_DEBUG`
- `NFS4_FLAT_NORMALS`
- `NFS4_ROAD_SHEEN`
- `NFS4_AMBIENT`
- `NFS4_AMB_TINT`

### HUD

- `NFS4_HUD_DUMP`
- `NFS4_HUD_LAYOUT_DUMP`
- `NFS4_HUD_POINT`
- `NFS4_HUD_PANEL_ALPHA`
- `NFS4_TEXT_POINT`

### 表盘

- `NFS4_DIAL_DEBUG`
- `NFS4_DIAL_ART_DUMP`

### 其余 243 个

其余多为**参数覆盖**（渲染/相机/HUD 的临时调参入口），
命名规律：`NFS4_<模块>_<参数>`。完整列表可用：

```bash
grep -ohE 'NFS4_[A-Z0-9_]+' crates/*/src/*.rs | sort -u
```
