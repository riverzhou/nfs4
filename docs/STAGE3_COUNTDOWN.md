# 阶段 3：引擎发车倒计时场景 vs 内存 dump 同帧 Vulkan 帧

## 当前门槛（已通过）

**内存重放 oracle = 0 差**：`scripts/check_memory_replay.sh` 重放
`pairfinal.full.bin` 的 NFS4MEMJ（frame 1455，即发售倒计时起跑格）→ 与同帧
RenderDoc Vulkan present 4K（`pairfinal.rdc_4k.png`）**MAE 0 / max 0 / 0 diff /
rgb_exact**（以及 gstatecheck 1433、gstatecheck2 1435 两套 live 对照）。这是阶段 3
的“第一门槛”，已过。

## 引擎路径基线（round 20，首次测量）

命令：`bash scripts/stage3_countdown_compare.sh`

- 引擎：`configs/state_bridge_grid.yaml`（`start_s=4908.15` 对齐 gstate 发车格），
  `--width 3840 --height 2160 --frames 2 --screenshot`
- 对照：`build/recon/journals/pairfinal.rdc_4k.png`（同尺寸）
- **MAE = 67.97**（8-bit 全通道；基线，不是通过值）

差距原因（已知、预期内）：

1. 引擎静态场景的 `render.gamma`/fog 等是按 2d5a305 之前的旧 shader 标定的
   （见 MEMORY_MAP §8「已更正」；shader 已由 memory oracle 验证，配置需重标定）。
2. 零售的 start lights 是灯/精灵画面；引擎还只画文字 3/2/1（前 5 s 静默）。
3. 相机/车模/对手模型与零售的差异；引擎是独立场景路径，不是 journal replay。

## “0 差第一门槛”与“引擎对拍”的关系

- memory_replay 0 差证明 **THRASH 驱动 + 公共 renderer 对零售帧是逐字节正确的**；
- 引擎对拍要在这之上对齐 **游戏逻辑/场景/相机/HUD**；当前 67.97 是起点。
- 复现：`bash scripts/stage3_countdown_compare.sh`（缺 gold 会 SKIP）。


## round 21 探针：直接把 baseline 的 gamma 搬进引擎（负结果）

用 `state_bridge_grid.yaml` 加 `render.gamma` 逐值跑 4K 引擎截图、对照
`pairfinal.rdc_4k.png`：

| render.gamma | MAE |
|---:|---:|
| (config 缺省，沿用引擎默认 0.68) | **67.97** |
| 0.9828767（NFS4MEMJ baseline 的实测 gamma） | 87.50 |
| 1.0 | 88.49 |
| 1.47 | 110.07 |

→ **直接把 dump baseline 的 gamma 搬进引擎反而更差**。说明引擎倒计时场景的
67.97 差距不是只看 gamma 能解决的：相机、车模、tex 调色/光照、HUD 面板都还没
对齐（引擎是独立场景路径，不是 journal replay）。在 stage 3 里不能“把 baseline
参数一贴就完事”；下一步应该按函数对齐（stage 2）先把相机/车/光照/HUD 的
数值逐字段对上，再回来测 MAE。

（未改任何配置；探针只写临时 `build/tmp/stage3_try.yaml`。）


## round 26：fov 测试的意外发现 —— 引擎 3D 场景当前几乎不可见

- countdown 配置：fov_y 30° vs 73.48° 的投影矩阵确实不同（vp.y −3.732 vs −1.3397），
  但成图**逐像素相同**（MAE 0）。
- `s1_road` static_cam fov 52°→30° 也 MAE 0。
- 看 960×540 成图：画面主要是 **HUD + 屏幕空间 sky/backdrop 横条**，3D 道路/车几乎
  不见（一条绿色带 + 白横条）→ **引擎当前场景几何没有被正常画出**（与 memory-verified
  nfs4-gfx 的基线状态不一致）。所以 stage3 的 68.05 不是靠 fov/相机调出来的差距；
  下一优先级是修引擎场景渲染路径（从 2d5a305 之后 shader 期望的 state/顶点语义查）。


## round 27：场景为什么看不见 —— 第一轮隔离实验

- `NFS4_RENDER_STATS=1`：**674 batches / 210,309 indices / 142,505 verts uploaded**，
  `render batches by lod {0:(442,183075),1:(27,3600),2:(56,5502),3:(149,18132)}`
  → 几何确实提交给 renderer 了，不是没画。
- `NFS4_SRC_ID=1` / `NFS4_TEX_ID=1` / `NFS4_SKIP_CAR_BATCH=1` 对成图 MAE 变化
  只有 1.1 / 0.03 / 0.0 → 不是贴图/车批次的问题。
- `NFS4_NO_FOG=1` 只改 MAE 0.03（fog 不是主因）。
- **`render.sky: false`** → MAE 87.7（全图均值 101.5→13.8，变暗）→ 关掉 sky 后能看到
  一个大灰色块状物（疑似车体）+ 黑背景；开了 sky 时它基本被 sky 盖住。
- 试探：在 sky 期间把 `thrash.state.depth_write=false`（结束时恢复 true）→ 截图
  与基线 **逐像素相同**（MAE 0）→ 不是简单的 sky 写深度遮挡（或 state 修改没进
  view key 的路径）。
- 下一步：查 sky 的 quad 是屏幕空间全屏带，为什么它先画却盖住场景；或 renderer
  depth/view-key 在 2d5a305 后的行为（`view_state_key().zwrite` 直接取 state）。

顺带修了 `journal_extract` events.json 的 bug：SetState 的数值 `kind`（0/1/2）
覆盖了事件类型字符串 `kind` → 改成 `state_kind`；重生成 pairfinal events.json 后
686 个 SetState 终于可见。retail 序列：`key4(ZBUFFER)=0 → DrawMesh → key4=1`，
key4=0 时不改 106(0x6A ZWRITE_ALT)（仍为 1）→ retail 自己也在 depth-test off 时
保留 zwrite=1。这解释了为什么上面的 depth_write 探针无效也不该乱改。


## round 28：根因方向 —— view key 不再跟随 `thrash.state` 的直接修改

读 `renderer.rs::draw_range` 发现 2d5a305 之后它 **忽略 `ui`（=`!depth_test`）参数**
（`let _ = ui;`），只用 `self.view_key`（由 `ThrashDriver::set_state` 推给
`renderer.set_view_key(view_state_key())`）。但引擎大量直接改 `self.thrash.state.*`
（`depth_test=false`、`cull=0`…）→ **renderer 的 view_key 停留在最后一次 set_state 的值**。

修复：`ThrashDriver::draw_indices` / `draw_mesh` 在调用 renderer 前
`self.renderer.set_view_key(self.view_state_key())`，让直接修改生效。
**memory oracle 三个 journal 仍 0-diff**（`pass=3 fail=0`）。

日志确认首 12 个 draw（idx=6，即 sky 四边带）的 key 是
`ViewStateKey { depth:false, zwrite:true, cull:0, blend:1, zfunc:0 }`。
这些 sky quad 是屏幕空间 `Rvx z=0` + zwrite=true → 写最近深度，后续 3D 场景
（depth test）被挡掉——这就是画面只剩 HUD/backdrop 的原因。

进一步试探（都随后回滚，未提交）：
- sync + sky 期间 `state.depth_write=false` → sky 完全不见（均值 101.5→13.8，等同 sky off）
  → 这个 `(depth=false, zwrite=false)` 的 pipeline 没有画出东西（可能未注册/未选择）。
- sync + sky quad z 改 1.0 / 0.999 → 同样 sky 不见（MAE≈sky off）→ 该 pipeline 下 z≈1
  的顶点很可能仍被深度测试剔掉。
- 保留提交的只有 view-key sync（单独对成图无变化，但这是正确性修复）。

下一步：在 view_key 路径下给 sky 选一个能真正通过深度测试的 z（或修
depth=false pipeline 的 zwrite/depthTestEnable 组合，使 retail 的
`key4=0 时 106 仍=1` 语义与引擎屏幕空间 quad 兼容）。


## round 29：深度无关 pipeline 确实存在 —— z=.999 仍不显示，待查

读 `create_pipelines` 的枚举（renderer.rs ~6315）：主 pipeline map 注册了
`depth ∈ {true,false} × zwrite ∈ {true,false} × cull 0..2 × blend 0..4`，
depth=false 时 zfunc 固定 0。所以 `(depth=false, zwrite=true, cull=0, blend=1, zfunc=0)`
是**真实注册的 depthless pipeline**（不是 fallback；compare_op 在 !depth 时为 ALWAYS），
`depthTestEnable=false`、`depthWriteEnable=true`。

因此 round 28 的观察更奇怪：给 sky quad z=.999 / 1.0 后 sky 完全不见（≈nosky）。
可能的方向（下一轮）：
1. z=.999 时 sky 被深度范围裁掉/精度问题（需试 z=0.5 等中间值）；
2. `Rvx::from_clip` 路径对 z 的处理（screen-space z 是否直接进 depth）；
3. 用一个 RenderDoc/帧抓看 sky 的 pipeline/depth attachment。

本轮未改代码（探针全部回滚，工作树干净）。


## round 30：z=0.5 的 sky 也不见 → 不是“z 太远”

- 临时把 `ThrashDriver::draw_quad` 的 z 从 0 改 0.5（所有屏幕空间 quad）重编，
  960p 截图均值 101.5→13.79，同样≈nosky（sky 消失），与 z=0.999 结果一致。
- 说明不是“z=.999 太接近远平面”：**只要 screen-space quad 的 z≠0，sky 就消失**。
  （depthless pipeline 的 compare_op=ALWAYS、depthTestEnable=false 已确认注册。）
- 待查：`vs_main` 的 `z=(clamp(in.pos.z,0,1)+push.params.x)*w` 里 `push.params.x`
  是 depth_bias（逐 batch 的 `state::DEPTH_BIAS` = 0 或 12/32768），对 sky 应≈0；
  以及 screen-space quad 的 `rhw=1 → w=1` 是否另有 clip 路径。
- 探针已回滚，工作树干净；未动 nfs4-gfx 内存 oracle。


## round 31：sky 用的确实是注册的 depthless pipeline（has=true），bias=0,gamma=1

在 draw_range 加回临时 key 日志（已回滚）：
- key `{depth:false,zwrite:true,cull:0,blend:1,zfunc:0}`，**`pipelines.contains_key` = true**
  → 不是 fallback，用的就是 `depthTestEnable=false` 的 depthless pipeline
- `self.depth_bias = 0`、`gamma = 1` → 推给 vs_main 的 `push.params.x=0`
  → `z = clamp(in.pos.z,0,1)*w`，z=0.5 应该是 NDC .5，深度范围合法

**谜团仍未解**：depth test 关闭的 pipeline 下，screen-space quad 的 z 从 0 改成 0.5
（或 .999）画面就少了这些带。可能得：
- 用 RenderDoc 抓一帧看 sky 的 pipeline 是不是我们以为的那个；
- 或把 vs_main 的 out.clip.z 输出出来做 GPU→CPU 回读调试；
- 检查 `layers`/overlay render pass 是否参与了这些 draw（sky 可能走另一个 pass/framebuffer）。
本轮无代码改动（探针回滚）；文档 round 31。


## round 32：修复！sky 写完深度后清深度 → 3D 场景可见

按 round 28 的判断（sky 以 depth test off + zwrite on 在 z=0 写最近深度，挡掉
后续 3D 场景），在 sky block 结束、`depth_test=true` 之后加：

```rust
self.thrash.clear_depth_rect(self.logical_offset.0, self.logical_offset.1,
                             lw as u32, lh as u32);
```

（`clear_depth_rect` 就是 `vkCmdClearAttachments` 的 depth=1.0，既有 API，镜像也用它。）

效果：960p 截图从“HUD+天空带”变成有灰色场景几何（均值 101.5→13.8）。4K
stage3 对拍 **MAE 68.05 → 48.48**。引擎截图均值 13.27 vs dump 帧 57.47
→ 场景终于出来了，但亮度/相机/内容还差很多（下一步）。

根因链：2d5a305 后 view key 由 set_state 权威 → 引擎直接改 state 被忽略
（round 28 已加 draw 时 sync）→ 现在 `(depth=false, zwrite=true)` 的 sky 像素
确实写深度 → 在 sky 后清深度即可让场景通过深度测试。

这个 `clear_depth_rect` 是给引擎屏幕空间 sky 的适配层；retail 的 sky 是真 3D
far 顶点，memory replay 仍 0-diff（未改 renderer）。


## round 33：场景可见后第一眼看是“车内视角” —— 相机符号/车模取向待查

修复深度后 4K 图（forward*+1.2325 的 dump 推导相机）：画面里是一大片灰色车体
（有尾灯/牌照形状），几乎挡满屏幕；MAE 48.48。
试把相机沿前向翻到后面（`-fwd*1.2325 + up*0.4999`）：MAE **43.07**（略微变好），
但图变成**从车底/车内往上看**的灰色车身（能看见轮拱、底盘）。换算 MAE 变好
只是因为图更暗；不是正确的 retail 取景 → 已回滚，保持 gstate 推导的 forward+ 符号。
说明：dump 的 camera−racer = forward*1.2325+up*0.4999 本身来自 gstate，符号应没错；
“车体挡满屏”更可能是**引擎车模朝向/原点**与 retail racer0 的取景关系还需对齐
（或 retail 相机在车内而引擎车模位置不同）。下一步：查引擎 car model 的
yaw/原点、与 retail racer0 的 position 是否同一参考点。


## round 34：大灰块就是玩家车 —— 相机在车体内；hide_car 后场景正常可见

- 在 `state_bridge_grid` 的 debug 里设 `hide_car: true`：960p 均值 13.79→**30.74**，
  图里出现向地平线延伸的道路、树、墙 → 之前挡屏的“灰色车体”就是**玩家自己车**。
  即 dump 推导的相机位置（racer + forward*1.2325 + up*0.4999）**在车体内部**
  （retail 的 startline 相机可能同样在车内，但 retail 看不到自己车：可能是背面剔除
  或 startline 隐藏玩家车）。
- 4K：hide_car 后 **MAE 48.48 → 43.12**，均值 30.3（目标 57.5）。
- 试全局 cull=1 / cull=2（`thrash.state.cull`）：均值 19.25 / 15.85，没达到 hide_car
  的 30.74 → 会把路面等单面几何也剔掉，不是合适做法。已回滚。
- 下一步：看 journal 的 cull state 值 / 是否绘制玩家车；在倒计时候选“隐藏玩家车”
  或按车批次做背面剔除。


## round 35：countdown 时不画玩家自己的车（retail 帧同样只见前方发车格）

- 查 journal：`key2(CULL)` 的 7 次 SetState **全是 0**（retail 这一帧根本没开剔除）
  → 所以不是 cull。retail 帧（pairfinal.rdc_4k.png）显示前方发车格和对手，**看不到
  自己的车**；而 dump 推导的相机就在自家车体内部（round 34）。
- 改 `render` 的 player-car 绘制门槛：`!self.hide_car && self.race.countdown <= 0.0`
  → countdown 期间不画玩家车（GO 后照常画）。
- 4K stage3：**MAE 48.48 → 43.12**（与 round 34 的 `debug.hide_car` 一致），
  均值 30.3（目标 57.5）。截图 docs/images/stage3_countdown_engine_baseline.png 已更新。
- 仍偏暗/偏灰：接下来看 lighting/fog/gamma/贴图调色（引擎 mean 30 vs 零售 57）。


## round 36：场景可见后重新 sweep gamma —— dump baseline 0.9828767 大胜旧默认 0.68

3D 场景可见、玩家车在 countdown 不画之后，重做 gamma sweep（4K vs pairfinal 4K）：

| render.gamma | MAE | mean |
|---:|---:|---:|
| 缺省（旧默认 0.68） | 43.12 | 30.3 |
| **0.9828767（NFS4MEMJ baseline gamma）** | **34.28** | **52.1** |
| 1.0 | 34.15 | 53.3 |
| 1.2 | 37.13 | 66.9 |
| 1.47 | 46.88 | 83.3 |
| 2.0 | 66.55 | 109.5 |

→ 在 `configs/state_bridge_grid.yaml` 的 render 里加 `gamma: 0.9828767`（dump baseline 值）。
stage3 MAE **43.12 → 34.28**，均值 30.3→52.1（目标 57.5）。
旧默认 0.68 是在坏帧上调出来的；round 21 那次“把 baseline gamma 贴进引擎更差”是因为
当时场景还没画出来（sky 挡屏）。

state_bridge 4 strict 仍 PASS，state-json/截图已重生成。


## round 37：按屏幕横带拆 MAE（gamma=0.9829 后 34.28）

| y range (2160) | MAE | engine mean | dump mean |
|---|---:|---:|---:|
| 0–300 | 20.0 | 43.4 | 39.0 |
| **300–600** | **83.8** | **62.5** | **135.7** |
| 600–1000 | 48.5 | 96.0 | 65.7 |
| 1000–1500 | 18.9 | 30.6 | 42.3 |
| 1500–1800 | 14.6 | 35.1 | 42.0 |
| 1800–2160 | 26.9 | 46.0 | 32.5 |

→ 最大差异在**天空带 (y300–600)**：引擎 62.5 vs dump 135.7（太暗），其次
y600–1000 引擎 96 vs 65.7（太亮：sky 渐变的分布/范围与 retail 不同）。
下一步：查 sky 的实现/颜色（HILLS env: sky_top 160,160,200；sky_bottom
102,117,115；fog_density 30；horizon_offset −1200）与 retail 帧的差异
（引擎目前是 3 条屏幕带 + draw_quad；retail 有山/城堡/云的 3D 几何）。


## round 38：天空带 83.8 的来源不是 sky 颜色本身

- sky 的渐变是**全宽屏幕空间 quad**（`draw_quad(0, lh*y0, lw, ...)`，见 lib.rs
  ~2058–2090）→ 不会是梯形；梯形是后面 scene 的深色地形把整幅天空切出来的
  → 该带差异主要是**地形/山脉几何覆盖**（retail 的亮天空多，engine 被黑色大山
  盖住）、以及 retail 有城堡/树等远景。
- 引擎的 SKY.QFS 远景 panorama 默认**不加载**（只有 `NFS4_PANORAMA=<HD*>` 才读）；
  试 `NFS4_PANORAMA=HD`：加载 `HDC0: 64x64`（不是真正的 panorama），均值 52.1→50.3，
  基本无帮助。
- 下一步：查 horizon 的 hill 几何是否过大/无误（retail 的城堡/树可能是 geometry
  或 panorama，应该是 SKY.QFS 的 HD* 正确名字），或 scene 的 hill 背面没画/过黑。


## round 39：HILLS SKY.QFS 定位

- 路径 `E:/NFS4/DATA/TRACKS/HILLS/SKY.QFS`（654,104 B，magic 10 FB）。
- `NFS4_PANORAMA` 是按图片名前缀在 `assets.sky.images` 里找；需要先列出 QFS 条目名
  才知道真正的 HD* panorama 名（本机无现成 list 命令，`tools/research/qfs.py` 只能
  解出 bin）。下一步：写个小脚本/用 nfs4-assets 列 SKY.QFS 名，再试 NFS4_PANORAMA。


## round 40：HILLS SKY.QFS 全是 64×64 色图 —— 没有 panorama

用 `nfs4-tools fsh-png HILLS/SKY.QFS` 解出 44 项：HDC0..7 / HDW0..7 / HNC0..7 /
HNW0..7 全是 **64×64** 的色图，加 SNNW/SUND/SUNN(128)/SUNW 太阳贴图 →
**没有大图 panorama**。所以 `NFS4_PANORAMA` 在 HILLS 补不了远景；
retail 帧里的亮天空 + 山丘 + 城堡是 **FRD/场景 3D 几何**。
→ y300–600 的 83.8 差异只能从**场景几何**解决（hill/建筑是否未被载入/太黑/被裁），
不是 sky 贴图或 panorama。

(解出的 PNG 仅在 build/tmp/skyout，未入库。)


## round 41：shading 不是“太黑”的元凶

- `NFS4_IGNORE_SHADING=1`（unlit）4K 图：MAE 34.28→**55.61**，mean 52.1→94.1（过亮）
  → 现在 lighting/shading 是帮忙的，不能去掉；问题仍在 hill/远景几何的覆盖与颜色。
- `render.max_detail` 默认 true、lod_far 4000 已确认（不是 LOD 裁剪）。


## round 42：backdrop 近裁/禁用探针都无影响

- `NFS4_BACKDROP_NEAR=1`（允许 <200m 的 backdrop）→ 4K MAE 34.28、mean 52.1 不变
- `NFS4_NO_BACKDROP=1`（全部 backdrop 跳过）→ 同样 34.28 不变
→ 这个帧根本没有被 backdrop 分支处理的 batch（`is_backdrop` 的贴图名没在场景里用到），
hill/城堡不是从这条路径丢失的。


## round 43：render stats 只有总量（674 batches / 210,309 idx / 142,505 verts）

`NFS4_RENDER_STATS=1` 只多一行 `road surface coverage: 72.0% covered, 28.0% filled by ribbon`。
没有 per-batch 屏幕包围盒/贴图信息；下一步需要在 scene 批处理循环里加一个
（env 门控）调试输出：batch 的 texture / lod / 屏幕 bbox / 顶点数，看 y300–600
里那片深色 hill 是哪个 texture/batch，再决定是缺贴图、被裁还是几何错。


## round 44：NFS4_BATCH_STATS 给出近景 batch 名单（960p）

`NFS4_BATCH_STATS=1` 输出 dist<120 的 batch：最多的是 118 m 的 **BID1/FLG1/FNC1/
GRB1/GRC1/GRD1/IGAT/INF2/RN01/SN05/SHDB/SHDL/SHDN** 等，以及**紧贴相机的**
`MU11 dist 8 idx 300`、`OVR1 dist 8 idx 108`、`OVR2 dist 8 idx 84`（OVR3 27、OVR4 65）。
MU11/OVR* 是 ground overlay 类（chunk-6 overlay flag / ground detail）；它们 dist≈8
很可能是画面里那大片地面/深色块的主要候选。下一步可单独跳过 OVR/MU11 看 MAE。


## round 45：skip overlay / skip MU11 探针（都不是元凶）

- 临时 `NFS4_SKIP_OVERLAY` 跳过 batch.overlay → 4K MAE 34.28 不变、mean 52.1 不变
  → overlay 批次不是那块深色几何（或者 overlay 判定为 false）。
- 加了临时按贴图名跳过（`NFS4_SKIP_TEX=MU11`）→ MAE **45.1**（变差）、mean 54.1
  → MU11 是帮忙的背景（地面/墙），不是元凶。
- 两个探针都回滚（`lib_pre_overlayprobe.rs`）；下一步需要看 batch 的屏幕 bbox，
  现在只靠 dist 猜不够。


## round 46：fog_density 用 dump baseline 1/255 → 33.99

场景可见后重测 fog（之前 round 21 的 NO_FOG 是坏帧，无意义）：
- `NFS4_NO_FOG=1` → MAE 35.14（变差）、mean 50.3
- **`NFS4_FOG_DENSITY=0.0039215686`（NFS4MEMJ baseline fog_density，1/255）** →
  MAE **33.99**、mean **55.2**（target 57.5）→ 采用
- 在 `configs/state_bridge_grid.yaml` 的 render 里加 `fog_density: 0.0039215686`；
  实跑 33.993（与 env 一致）。state_bridge 4 strict 仍 PASS，960 图/JSON 重生。


## round 47：fog 后按带复测（MAE 33.99）

| y | MAE | eng | dump |
|---|---:|---:|---:|
| 0–300 | 20.3 | 45.1 | 39.0 |
| 300–600 | 82.8 | 64.6 | 135.7 |
| 600–1000 | 47.7 | 98.9 | 65.7 |
| 1000–1500 | 18.8 | 38.8 | 42.3 |
| 1500–1800 | 14.3 | 35.8 | 42.0 |
| 1800–2160 | 27.0 | 46.3 | 32.5 |

天空带仍最大（82.8）；y600–1000 仍偏亮（98.9 vs 65.7）。


## round 48：可用调试环境变量清单（供后续探针）

`grep -o 'NFS4_[A-Z_0-9]*' crates/nfs4-engine/src/lib.rs | sort -u` 有 200+ 个门，
与当前阶段相关的：`NFS4_AMBIENT`（只在 mirror 路径 1089 附近用）、`NFS4_AMB_TINT`、
`NFS4_GRB_*`/`NFS4_GRC_*`（草色）、`NFS4_CLOUD_*`、`NFS4_SKY_*`、`NFS4_FOG_*`、
`NFS4_FLAT_NORMALS`、`NFS4_EDGE_MODE`、`NFS4_PANORAMA`、`NFS4_DUMP_BATCHES`、
`NFS4_BILLBOARD_*`、`NFS4_CAR_*`、`NFS4_HUD_*`、`NFS4_DIAL_*`、`NFS4_LIST_*` 等。
未逐个试；下一步可用 `NFS4_CLOUD_*` / `NFS4_SKY_*` 看天空带亮度的可调项。


## round 49：NFS4_SKY_MODE=retail（九段 retail 渐变）探针

- 4K：MAE **34.20**（vs 33.99 baseline 略差）、mean **56.7**（target 57.5，更近）
- 不采用（MAE 没变好）；说明天空带差异不只是渐变段数/顺序。


## round 50：逐贴图 skip sweep（NFS4_SKIP_TEX=<substr>，永久调试 knob）

`NFS4_BATCH_STATS` 的 37 个 close batch 逐个跳过跑 4K MAE（baseline 33.99）：

- 大多数 33.99 → 该 batch 对成图无影响
- 略变好：`RN01` → 33.85（几乎没差）
- 变差（重要背景）：`SHDB` 36.97、`MU11` 44.04、`WEL4` 67.33
- **没有任何单个 batch 跳过能让 MAE 大幅变好** → 深色天空带不是某一个 batch 的锅，
  是**整体 lighting/覆盖分布**（或一批未 close 的 far batch）。

新增 `NFS4_SKIP_TEX=<substr>` env（按 track_texture_names 解析后的贴图名子串跳过
scene batch）——调试工具，永久保留。


## round 52：全量 131 个 scene 贴图名 sweep（960p）—— 仍无单点元凶

- `NFS4_DUMP_BATCHES=`（空前缀）可 dump 全部 674 batch；唯一贴图名 **131** 个。
- 960p baseline 34.19（gold 缩到 960）；逐个 `NFS4_SKIP_TEX=<name>`：最好的 RN01
  34.12（≈没差），跳过 WEL4 67.86、MU11 44.18、SHDB 37.29（变差），`''`（匹配所有）88.46。
- **没有任何一个贴图名能让 MAE 明显变好** → 那片深色覆盖不是 scene batch 的某个
  贴图，可能是 sky block 自己的其它绘制（3D sky dome / sun / streak 等）或大量
  不同贴图的几何叠在一起。
- 下一步：直接读 sky block（1974..2320）里所有非梯度带的绘制（sky dome，sun，
  streaks）以及它用到的 z/深度写入；或把 sky block 整个跳过看画面（估计变黑）。


## round 53：batch.center 投到屏幕 → 只有 8 个落在 y300–650，且全在屏外

- 临时 log `vp * batch.center` 的 ndc→屏幕（960→4K 用 lw/lh=logical）：
  只有 8 个 batch 的 center 投到 y∈[300,650]，screen x 全是 −7983 / −11665 等远离屏外
  → `batch.center` 不是视觉包围中心（很多 batch 的 center 是几何质心/整体中心），
  不能用它来判定屏幕覆盖。
- 探针已回滚（`git checkout lib.rs` → HEAD a30884e）。
- 下一步：要给 batch 的**顶点**做真屏幕 bbox（在 transform_into 之后统计），而不是 center。


## round 54：真实顶点屏幕 bbox（NFS4_BATCH_BBOX）—— 只有左侧 5 个 batch 的顶点落在天空带

在 transform_into 之后用 `rvx[i]`（rvx[i] ↔ scene.vertices[i]）按 batch.indices 统计
落在屏幕 (x 0..lw, y 300..650) 的顶点数：

| 贴图 | on-band verts | x | y |
|---|---:|---|---|
| tr:78 | 31 | 461..636 | 304..557 |
| tr:79 | 18 | 468..1730 | 315..613 |
| tr:71 | 10 | 421..560 | 302..373 |
| tr:77 | 6 | 558..1730 | 378..427 |
| tr:70 | 5 | 421..558 | 302..349 |

（x 是 logical 2880 宽，乘 4/3 + 480 才是 4K 像素；y 相同）
→ 都只在**左侧**，覆盖不到画面中央的深色区（x≈1400..2200 logical）；说明中央的
深色不是“顶点落在带内的 batch”，而是**顶点在带外但三角形跨过大区域**的几何
（bbox 会很大），或者根本不是 scene batch。
- 新调试 knob `NFS4_BATCH_BBOX` 保留（env 门控、只在设置时算）。


## round 55：点内三角形探针 —— dark pixel (logical 1440,400) 被 3 个 batch 的三角形覆盖

`NFS4_BATCH_COVER=1`（env 门控，probe 在 transform 后用 vp 重新投影 scene 顶点，
点在三角形内 + clip.w>0）对 (1440,400)（=4K (1920,400)，中心深色带内）结果：

- **MU01** 12 个三角形命中（idx 72）
- **GRB1** 1 个（idx 2664）
- **MU11** 1 个（idx 300）

但 `NFS4_SKIP_TEX=MU01` → 4K MAE 仍 33.99、mean 55.2、中心像素仍 (40,43,61)（没变化！）
GRB1 skip 也没变，MU11 skip 变差（44.18）。
→ 单点覆盖判定有 false positive，或真正的可见面是别的 layer（深度/顺序/贴图透明）。
下一步：对 3 者做组合 skip，或给 draw 顺序/深度做日志。


## round 56：3 个覆盖 batch 组合跳过 → 更差（48.18），说明覆盖探针有 false positive

`NFS4_SKIP_TEX=MU01,MU11,GRB1`（支持逗号分隔多子串）4K：MAE **48.18**（vs 33.99），
mean 66.8，中心像素 (22,23,35)（更暗）→ 不是这三个在把中心涂黑，point-in-triangle
判定可能有 bug/false positive（或它们被更深的几何盖住）。
下一步：不再沿这条线；改回读 dump 的 NFS4MEMJ 这一帧的 draw/state 顺序，看 retail 在
同一位置画了什么（基于 journal 的逐 draw 恢复而不是猜 scene batch）。


## round 57：retail 覆盖点的是 sky 的 draw 8/53（z≈.999/.9986，color 0x8e8eb0）

读 stream.bin + events（画点 (1920,400) 的三角形内插）：

- retail 命中：draw 8（event 29, z=0.9993, color 0xff8e8eb0 ≈（142,142,176)）
  与 draw 53（event 80, z=0.9986, color 0xa4a4a4a4）→ 都是 **sky 渐变 quad**
  → dump 在该点是亮天空（~185），印证。
- 尝试把 131 个贴图名拼成逗号 env `NFS4_SKIP_TEX=<all>` 想“跳过全部 scene”看
  sky 是否暗：结果图仍显示场景（skip 没生效）→ 该方式不可靠（env 过长/名字不匹配）。
  不能据此下结论。下一步：用真正的 `NFS4_NO_SCENE` 或 debug 标志跳 scene。


## round 58：NFS4_NO_SCENE 跳过全部 scene batch → 中心 y400 变亮（136,144,165）✅

新增 env `NFS4_NO_SCENE=1`（batch 循环 break）。
- 4K no-scene：中心 y400/460/520/580 = (136,144,165)/(131,139,158)/(135,142,161)/(134,142,162)
  → **sky2 的 134,141,162 出来了** → 证实 scene batch 里有什么在 y<~400 盖着。
- 但 y200–300 仍暗（44,43,50 / 42,41,64）：在 **x1000、x2700、x3200 是亮的**
  (134,141,162 / 142,150,170)，而 **x500、x1400、x1700、x2300 暗** → 还有一个
  **非 scene-batch 的绘制**在左上/中间偏上画深色形状（可能是 mirror 边框/树的 billboard/
  sky 捕捉的其它 draw）；`NFS4_SKY_TOP` 覆盖无效（说明不是 top band）。
- `NFS4_CLOUD_ALPHA=0`、`NFS4_NO_STREAKS=1` 都改不了 y200–300 的暗 → 不是云/streak。
- 结论：天空带差 = scene batch 的某几何（y<400）+ 另一个非 batch 的暗形状（y200-300）。
  下一步：用 `NFS4_NO_SCENE` + 二分掉 / NFS4_SKIP_TEX（单个名字）继续缩小。


## round 59：找到元凶！OVR2 与 MU11 两个 overlay 贴图把天空带涂暗

新 knob `NFS4_ONLY_TEX=<substr>`（只画匹配的 batch）。
- `ONLY_TEX=MU11` → 中心 y400 = (40,43,61)（与 baseline 相同！）；`ONLY_TEX=MU01/GRB1` → 亮 136
- 960p 对 130 个贴图名做 `ONLY_TEX` sweep，看 (480,100) 是否变暗：
  **dark-only = [OVR2 → (22,23,35), MU11 → (40,43,61)]** → 正好两层
  （baseline 40 = MU11 在 OVR2 之上；skip MU11 → 露出 OVR2 的 22）
- `NFS4_SKIP_TEX=OVR2,MU11` → 中心 y400 变亮 **136,144,165**（sky2）✅，但
  4K **MAE 33.99 → 39.82**、mean 67.5（太亮）→ 这两个 overlay 是“整体帮忙、天空带出错”
- 结论：天空带差来自地面 detail overlay（FRD chunk-6 的 MU11 / OVR2）在远/上方也画、
  且颜色偏暗；下一步查它们的几何范围/UV/深度（应该只铺在地面上，而不是盖过天空）。


## round 60：overlay 的绘制状态

- batch.overlay 的 tint 是 `[1,1,1,0.55]`（alpha 0.55），alpha_blend 默认 true（thrash_state）；
  所以是半透明地盖在 sky 上。retail 在 (1920,400) 只有 sky 的 draw 8/53（流里没有
  overlay 三角形盖这一点）→ engine 的 chunk-6 overlay 几何在这帧**多画/画错位置**。
- `NFS4_DUMP_BATCHES=` 列出 MU11 只有 2 个 batch（center -1604.9,7.5,-238.5 tris24 与
  -787.6,19.9,396.6 tris10），但 BATCH_STATS 的 MU11 dist8 idx300 是 100 个三角形 → 名字
  解析/统计口径可能不同（track_texture_names 索引 vs assets.texture_names）。
- 下一步：查 chunk-6 overlay 的顶点组装（FRD ground detail，chunk 6）为什么覆盖到天空；
  或看是否该 batch 的 index/vertex offset 错位导致三角形连到远处。


## round 61：改 overlay 的 tint alpha（0.2..1.0）或给 overlay 开 ALPHA_BLEND 都无效果

- 临时把 overlay tint alpha 做成 env（0.2/0.3/0.4/0.5/0.55/0.7/1.0）→ **MAE 全部 33.99、mean 55.2** 不变
- 临时在 overlay 的 draw_indices 前 `set_state(ALPHA_BLEND,1)`、之后回 0 → 同样 **MAE 33.99、
  center400 仍 (40,43,61)** 不变
→ overlay 的 alpha/tint/alpha_blend **对这个像素没有影响**；可能绘制走的是另一条路径
（overlay 层 render pass?）、或 tint 没进时实际用的 paint；下一步读 `draw_indices` 的
tint/混合路径或看 overlay 是否在别的地方又被画一遍。
探针已回滚（`git checkout lib.rs` → HEAD dfe7c6d）。


## round 62：重大更正 —— MU11/OVR2 不是 overlay（overlay=false, lod=3）

在 `NFS4_DUMP_BATCHES` 日志里加上 `overlay/lod` 后：

- `MU11` 3 个 batch: tris2/88/100，**overlay false，lod 3**（center −72.7,10.2,60.2 的那个=dist 8 的近景）
- `OVR2` 2 个 batch: tris32/28，**overlay false，lod 3**

→ 上 round 60–61 关于 “overlay tint alpha / alpha_blend” 的探针**测的不是它们**
（`batch.overlay` 那个分支根本没走到），所以“alpha 无效果”也不奇怪。
正确描述：MU11/OVR2 是 **lod3 的普通地面 detail batch**（不是 chunk6 overlay 标志），
它们用普通 batch_tint 被画成深色并盖住天空带。下一步：查 lod3 几何/贴图的颜色与范围
（为什么它盖到 y400）。


## round 63：cover 探针打印世界坐标 —— MU11 命中三角形在相机左前 ~10m，坐标可疑

`NFS4_BATCH_COVER` 命中三角形的 world 顶点：

- MU01: 3 顶点同一点 (−1614.19, 8.55, −246.13) → 退化三角形，属于 **false positive**
- GRB1: (−89.3,15.8,55.7) (−96.1,15.2,38.5) (−85.6,15.2,53.0)
- MU11: (−85.70,10.01,54.02) (−89.14,13.14,56.51) (−85.44,12.55,53.83)

相机位置 ≈ (−79.7,8.6,64.3)，朝向 (0.804,−0.582)：上述点在相机**左前方 ~10m**
（forward dot ≈ −0.2，几乎垂直于前向）→ 应投到屏幕极左，不应命中 center (1440,400)。
→ 说明 **cover 探针的 point-in-triangle 结果也不可靠**（w/clip 或符号），它的其他
命中需打问号。下一步：先用一个真实的“已知像素颜色=某 batch”来校准 cover 探针，
或直接关掉 MU11/GRB1 的三角形看 y400 是否变亮（ONLY_TEX=MU11 已经会暗）。


## round 64：两个探针互相矛盾，需要先校准

- `NFS4_BATCH_BBOX`（用真正的 `self.rvx` = from_clip 后的屏幕坐标）列出 y300–650
  内有顶点的 batch = tr:78/79/71/77/70，**没有 MU11**。
- `NFS4_BATCH_COVER`（自己用 vp 投影再 point-in-triangle）却说 MU11 命中 center。
- 而 `ONLY_TEX=MU11` 又确实把 (1920,400) 变暗到 (40,43,61)。
→ 三个观察只能有一个解释：cover 探针的投影和渲染时不同（或边界/退化），或
ONLY_TEX 的效应来自副作用而不是覆盖。先不再扩散；下一次先做“只画 MU11 时把该
batch 的 rvx bbox 打出来”的对照。


## round 65：矛盾解除 —— tr:77 就是 MU11

`ONLY_TEX=MU11 NFS4_BATCH_BBOX=1` → bandbbox **tr:77 inside 6 x 558..1730 y 378..427**
（round 54 的列表里就有 tr:77，之前没把它和 MU11 对上）。
→ 两个探针一致：**MU11(=tr:77) 的 6 个顶点在 band 内，确实覆盖中心像素**。
bandbbox 日志现在也解析出贴图名（`tr:77=MU11`）。


## round 66：实际渲染相机是 (−79.71, 8.04, 64.28), yaw 0.9599, pitch 0, fov 73.48

BATCH_BBOX 日志打印的相机状态：pos Vec3(-79.71078, 8.04024, 64.27546)、yaw 0.9599、
pitch 0、fov 73.48。与之前从 gstate 推的 “camera y≈8.62” 不完全一致（y 8.04）——
需要确认 `spawn_car_at_start` 的公式是否被后续覆盖/或者我们算错了 up 项。
（yaw 0.9599 也与我们估计的 0.944 有差）。
下一步：从 camera pos 手动投影 MU11 的 6 个 band 顶点，验证 rvx x558..1730 的来源，
确认它们真的在前方（之前对 world 坐标的手算得到 fwd dot只有 ~1m）。


## round 67：相机 y 8.04 的疑问解决 —— spawn 的 `position` 局部量 y=7.7006（不是 car.pos 8.2785）

打印 spawn_car_at_start 的 fwd/up：fwd (0.8125,-0.1267,-0.5690)，up (0.1038,.99194,-.0727)，
position y **7.7006**（不是 car.pos 的 8.2785；lane 偏移后/参考点的差异）。
camera = 7.7006 + (-0.1267*1.2325) + (.99194*.4999) = **8.0402** ✓ → 公式没错，
之前“y 8.62”的估算是因为用了 car.pos.y 8.278。相机 y 8.04 是正确的。
（fov=73.48 也已对齐 gstate。）


## round 69：NFS4_BATCH_VERT —— MU11 的 in-band 顶点在相机上方 4–5m，z>1（被 shader clamp 到 1）

`NFS4_BATCH_VERT=MU11`（ONLY_TEX=MU11）输出 in-band 的 rvx 顶点：

- idx 130442 / 130459：rvx (1730,427) **z=1.036** world (−71.80,12.16,56.91)
- idx 130452 / 130467：rvx (558,378) **z=1.021** world (−76.10,13.30,66.54)

相机 y=8.04 → 这些世界点高 4–5m，靠近相机（几米），且 **ndc.z 1.021–1.036 >1**。
`vs_main` 会 `clamp(z,0,1)` → 变成 z=1（far），depth test LEQUAL 对 clear=1 通过 →
仍会画到屏幕上（盖住 sky）。→ 这是相机旁的高地/坡（可能是路边的山坡），retail 同样有
地形但它亮；下一步查 MU11 的贴图/tint（为什么画成 40,43,61）还是几何真的多画。


## round 70：max_detail:false 无变化 —— lod3 不在 LOD 过滤里

试 `render.max_detail: false`（让 LOD 过滤跑起来，看 lod3 detail 是否被 distance cull）：
4K MAE 33.99 / mean 55.2 / center400 (40,43,61) **完全不变**。
读代码：LOD 过滤只处理 `lod 1/2`，`_ => {}`（lod0 和 **lod3**）永远不被裁。
所以 MU11/OVR2（lod3）不受 max_detail/lod_far 影响，这条路也排除。


## round 72：dump 帧是倒计时灯状态 1（不是“静默期”）—— 新增 debug.countdown_s

- gstate 1435 sim=452/512（light 1 阈值 448）；向后 ~20 帧到 frame1455 ≈ sim 462，
  仍 <512 且 ≥448 → **pairfinal 帧的灯态 = light 1**（retail 画面：三个红灯+最右绿灯）。
- 我们的 baseline 截图 countdown=7.92s（elapsed≈5 tick，light 0 静默）→ **相位不同**。
- 新增 `debug.countdown_s: Option<f32>`（main 里 `engine.set_countdown_remaining(s)`）：
  设 0.9 → 2 帧后 countdown≈0.82 → elapsed≈459 → light1。
- 4K 试 countdown_s = 0.9 / 1.5 / 2.1 / 0.5 → MAE 全是 **34.25**（比 baseline 33.99 略差）
  → 相位对齐后引擎显示数字 "1"（原本无字），retail 是绿灯图形，文字反而多差 0.26。
  采用：字段保留，默认 None（不改 state_bridge_grid）。


## round 74：找开始灯图形 —— 命中 draw 6979–6988（纹理 slot 16=64x64 / 21=32x32，黄字色）

对 retail 灯区像素（如 4K 1850,720 / 2050,720 …）在 stream 里找覆盖 draw：
命中的是 **draw 6979–6988**（按 texture slot 16 / 21 交替），它们的顶点颜色是
`0xffe0e027`（黄绿亮）等、4 顶点 quads、bbox 中心 ~x1688..2145 y829..864
（每个 quad 的 x 都一样，可能是细分片/字模片，不是整个灯罩）。
slot 16（64×64）与 21（32×32）的纹理是灰白色（中心 (238,255,255)/(255,255,255)），
靠顶点色染黄 → 看起来是灯/字样的一部分，而不是 4 个红灯+绿灯光罩本身。
下一步：把 6979–6988 的 4 顶点坐标/UV 导出看形状；或直接在 engine HUD 里
用 rectangle 画 4 个圆灯（红/绿）先不如“对齐 retail 的顶点色/几何”准确。


## round 75：6979–6988 其实是退化 quad（4 顶点同点）→ 覆盖命中仍是退化 false positive

打印 6979–6988 的顶点：每个 draw 的 4 个顶点 **x,y,z,rhw 完全相同**（如 1898,828.8,
z .997,rhw .004；uv 0..1）→ 零面积三角形，实际画不出东西。
→ 我的 point-in-triangle 判据 `!(neg && pos)` 把退化三角形（cross 全 0）也算命中
（和 MU01 同毛病）→ 这两轮“命中灯区”的结论不可信；灯的真实 draw 还没找到。
下一步：应在判据里排除 `den≈0`（|cross|<eps）；再重新找灯区像素的 cover。


## round 76：修好退化三角形后，灯区的真实 draw 找到了

排除 den≈0 后，retail 灯区像素（1850,720 等）的覆盖 draw：

- **94 / 95**：bbox 1259..2440 × 533..944，texture **slot 197 / 198**（64×64），白色顶点
  （0xffffffff）→ 整个灯区的大面板（可能是灯罩/背板）
- 48/49 (tex 205) 灰白，41 (tex 205)
- 末尾 HUD 阶段：**7401**（tex 219, 顶点色 0xffffffff，bbox 1656..1872 × 648..864）
  与 **7402**（tex 219, 顶点色 **0xff00ff00 纯绿**，同 bbox）→ 就是**点亮的绿灯**！
  还有 7394（纯黑 0xff000000，同 bbox）→ 未亮灯罩。
- 7/9 是大背景 sky 分块（tex None）不影响。

→ 下一步：在 engine HUD 里照此画 start lights：3 个黑灯 + 1 个绿灯（绿色 quad 在
1656..1872 × 648..864 的 4K 系坐标），灯罩/背板用 94/95 的逻辑（当前先不做贴图）。


## round 77：按 retail 几何画实心红绿方块的灯 → 变差（35.49 vs 文字 34.25）

在 countdown HUD 里按 dump 的四个 216×216 灯格（4K 实际 x=1008+216*i, y=648；
逻辑 2880 宽下 x=528+216*i）画实心红/绿方块（light 1: 3红+最右绿）：
- `countdown_s=0.9`：MAE **35.49**（文字 "1" 时 34.25，baseline 33.99）→ 更差
- 原因：retail 的灯是贴图 219 的圆灯/灯罩（白高光 + 红/绿 tint + 黑底 7394），
  不是实心色块 → 得用纹理 219 的 art 才可能改善。
- 已回滚（git checkout lib.rs → HEAD 1300130 的 countdown 文本版）。


## round 79：在 HUD98.QFS 里按像素找 journal slot 219 灯 art —— 没有 exact match

`nfs4-tools fsh-png E:/NFS4/DATA/GAMEART/HUD98.QFS` 解出 40 张 →
与 journal `slot_0219_256x256.png` 比较 RGBA 像素（size+getdata）→ **无 exact match**。
→ 灯 art 可能来自别的 QFS（FEART/MENUS…）或由多张合成/经调色板变换；下一步可从
retail 的 HUD 绘制代码找纹理名，而不是猜 QFS。


## round 86：MU11 z>1 的 clamp 假说（待验证）

MU11 的 in-band 顶点 ndc.z = 1.021/1.036 >1，`vs_main` 的 `clamp(z,0,1)` 会把它们
压成 z=1（far 平面）→ 本来 Vulkan 会裁掉的几何仍被画出来（shader 注释说 retail 也
fmax/fmin 夹到 0..1，所以如果 retail 的相同几何 z 也>1 也会画）。
区别可能在于：retail 的这些顶点 z 并未>1（相机/投影/几何略有不同），或 retail 的
该 detail 几何在该处不存在。
验证需要把 MU11 的 6 顶点深度与 retail 对应几何对比——目前 journal 只有屏幕空间
Rvx（无世界坐标），无法直接对。下一步可以做：在 engine 的 `scene.transform_into` 里
对 MU11 的这 6 个顶点打印 world/clip/z 并找出它们的来源 FRD chunk，再与 retail 的
frd 几何对照。


## round 88：z>1 过滤探针（NFS4_CULL_ZGT1）—— 无变化，clamp 假说不是主因

在 engine 的 scene batch 循环里临时按 `rvx.z` 过滤三角形：
- 过滤掉「3 个顶点都 z>1」的三角形 → 4K MAE 33.99、mean 55.2、center400 (40,43,61) **不变**
→ 覆盖中心的那块 MU11 三角形至少有一个顶点 z≤1（被滤波保留）→ 不是 “整块 z>1 被 clamp”
导致的遮挡。假说排除。探针已回滚（lib.rs 回 lib_pre_zcull）。


## round 90：NFS4_TRACK_CHUNKS 逐 chunk 排除 → chunk 7 是 MU11/OVR2 所在层

（逐 k 排除 0..10 各 chunk，4K）
- **排除 chunk 7** → 中心 (40,43,61) → **sky2 (136,144,165)**，mean 55.2→67.4，MAE **39.81**（更差）
- 排除 chunk 2 → MAE 33.95（略好）；其余 33.99–34.01 基本不变
→ MU11/OVR2 属于 FRD chunk 7 的 detail 几何（不是 chunk6 `horizon strip`）。
注释说默认应 skip chunk2/6，但代码 `or_else(|| Some(0..11))` 其实全含；
排除 2 略好（33.95）——可按注释改回默认 skip2/6，但差异很小（0.04）。


## round 98：用既有 `NFS4_PROBE=1920,400` 射线探针独立确认：命中 MU11，t=10.02

`NFS4_PROBE=1920,400 NFS4_TRACK...` 4K run 输出：

```
probe (1920,400) -> MU11 t=10.02
  p0=Vec3(-72.419395,12.721832,63.869884)
  p1=Vec3(-71.80208,12.158387,56.91423)
  p2=Vec3(-75.50645,12.7043,59.613773)
```

- 独立探针（射线求交，不是 point-in-triangle）也命中 **MU11**，距离 10 m；p1 就是
  in-band 顶点 130442 的 world 坐标 → MU11 的三角形确实是盖住该像素的那个。
- 结合 chunk 7 排除实验（round 90）→ 是 **chunk 7 中景植被带**的多边形。
- 下一步：查 retail 为什么这个 chunk7 三角形不在该像素（距离 cull？视角？LOD？
  或 retail 的 chunk7 选择的绘制条件）。


## round 99：恢复默认 chunk 过滤（skip 2 & 6）—— MAE 33.99 → 33.947

发现 `track.rs` 注释说默认 skip chunk2/6，但代码现在是 `Some((0u8..11).collect())` 全含；
git 历史 00a792d 曾是 `(0..11).filter(|c| *c != 2 && *c != 6)` → 后来被改回全含（回归）。
改回注释/00a792d 的默认（skip 2、6；`NFS4_TRACK_CHUNKS` 仍可覆盖）→ 4K MAE **33.947**
（略好 0.04），中心还是 (40,43,61)（chunk7 的 MU11 不受影响）。


## round 102：chunk7 可见性候选 —— FRD polygon 的 texflags/animflags 引擎从未使用

`nfs4_assets::frd::Polygon` 有 `texflags: u16`、`animflags: u8`，但 track.rs 只在
一处 debug 打印里读它们（`NFS4_LANE_DEBUG`），**渲染路径完全没用** → 可能 retail 用
这些标志（或 animflags 动画）决定 chunk7 植被是否/何时画。
下一步：把 chunk7 的 MU11/OVR2 多边形的 texflags/animflags 分布打出来（或与其它已正常
绘制的 chunk 对比），看是否有 bit 能解释“不该画在 sky 带上”。


## round 103：MU11 的 chunk7 多边形 texflags 分布：64 个 texflags=16 / 30 个 texflags=0

临时 `NFS4_POLY_FLAGS=MU11` 日志（已回滚）：MU11 = chunk 7, tex 77, anim 0；
**texflags 16 有 64 个多边形，texflags 0 有 30 个**（另 1 个属 tex 76）。
→ texflags 的 bit4(16) 可能是某种标记（双面/不投影/受光?），但还没有反编译侧
使用语义，不能据此过滤。


## round 106：texflags bit4(16) = mirror（未证，来自 OpenNFS 注释），不是可见性

`docs/ASSET_FORMATS.md:305`：`texflags` 0x8000 backface-cull，0x0010/0x0020 **mirror**
（INFERRED，取自 LibOpenNFS）。所以 MU11 的 texflags 0/16 只是镜像 UV 与否，不是
可见性/绘制条件 → **flag 假说也不成立**。下一步回到 chunk7 的其它可见性路径（距离/视角
/在 retail 的绘制选择）。


## round 111：ASSET_FORMATS 说「原版按距离决定叠加哪些层」；chunk7 = 道具/植被 billboard

读 `docs/ASSET_FORMATS.md` §FRD 几何层：chunk 0 基础 / 2 中景 / 4 近景 / 6 地面细节 /
**7 道具/植被 billboard (1741 polys)** / 9 远景；原文：「原版按距离决定叠加哪些层」，
engine 目前是「其余细节层 (6/7/9) 始终绘制」。

→ 可能 retail 对 chunk7 有距离选择（近处不画），而 engine 一直画 → MU11 的 10m 近处
植被多边形挡在天空带。验证：需要 engine 的 Batch 带 chunk 信息（现在 Batch 只有 lod/
overlay，不记 chunk）→ 下一步给 TrackBatch/Batch 加 `chunk: u8`，按 chunk7 距离条件
试探（如近处 skip）。


## round 112：近距 chunk7 剔除（NFS4_NEAR_DIST/NFS4_NEAR_TEX）也不改善

新增 env `NFS4_NEAR_DIST=<m>` + `NFS4_NEAR_TEX=<substr,...>`（dist < X 且名字匹配的
batch 跳过）。试 `NFS4_NEAR_DIST=50 NFS4_NEAR_TEX=MU11,OVR2`：
4K MAE **39.77**（与全局 skip 两者 39.82 差不多，仍比 33.947 差），中心变 sky2 (136,144,165)
→ 近距剔除也不能改善（说明 near chunk7 也在其它地方帮忙）。knob 保留。


## round 116：给 MU11/OVR2 强制 alpha-test 也没变化

临时 `NFS4_ALPHA_TEX=MU11,OVR2` → batch.alpha_test 强制 true（`set_alpha_test(7, ref)`）：
4K MAE 33.95（不变）、中心仍 (40,43,61) → 贴图 alpha 可能全不透明（或无 cutout）；
alpha-test 不是差异来源。探针已回滚。


## round 118：新假说 —— engine 忽略 texflags 的 mirror 位（0x10），可能采到暗的部分

之前只把 texflags bit4 当“可见性”排除；但 docs/ASSET_FORMATS 说它是 **mirror**（UV 镜像）。
engine 的 track loader **完全没用 texflags**（只 debug 打印）→ 对 texflags=16 的 MU11
多边形，retail 可能镜像采样，而 engine 照原样采样，采到了贴图的暗部 → 看着“深色”。
（MU11 的 64 个 texflags=16 / 30 个 texflags=0 正好可以 A/B 验证）
下一步：在 track loader 把 texflags 传给 batch/UV（u→1-u when 0x10），对比 MAE。


## round 119：texflags mirror(0x10) 的 UV 翻转探针 —— 只把中心从 (40,43,60) 变 (41,44,66)，无济于事

临时在 track loader 对 `poly.texflags & 0x10` 的 MU11 多边形做 `u=1-u`：
4K MAE **33.98**（≈33.947），mean 55.5，c400 (41,44,66) → 镜像采样不是“暗成 40”的原因。
探针已回滚。mirror 假说也排除。


## round 138：从 dump 读出 retail 太阳方向 `light.sun_x/y/z`（44 scalars）— 和 engine 公式不一致！

- `sub_4C9C30` 把 `sub_547270(...)`（用 theta/-rho 的旋转矩阵）的 v13[6..8] 写到
  `unk_5BA2FC`, `5BA300`, `5BA304` → 太阳方向。
- 从 pairfinal dump 读这三个 f32：**(-0.5831505, 0.8090170, 0.07366879)**
  → y=cos36°（.809017），水平模=sin36°（.58778）；elevation 36° 而非 theta .77。
- 已加入 `memory_symbols.yaml` 的 `light.sun_x/y/z`（verified），scalars **41→44**；
  两份 oracle JSON 重生（dump_state --check 通过，0 missing）。
- **engine 的 `scene_lighting.sun`** 目前用 `(cosθ·sinρ, sinθ, −cosθ·cosρ)` →
  (0.1073, 0.6961, −0.7098)，与 dump **完全不符** → 那个“not yet confirmed”的公式是错的，待换。


## round 138b：把 engine 的 sun 换成 dump 向量后 MAE 33.947→33.963（噪声级），仍按 dump 采用

在 `scene_lighting.sun` 用 dump 的 light.sun_x/y/z (NFS4_SUN_DIR 可覆盖，默认取
-0.5831505,0.8090170,0.07366879，来自 sub_4C9C30)，替换原来 θ/ρ 的错误公式：
4K MAE 33.947→**33.963**（差 0.016，噪声级），c400 (39,43,61)。
→ 按「dump 为准」采用（原公式已被证明不符）。注意：这是 HILLS pairfinal 的太阳方向，
其它 track 仍需各自从 dump/公式取；theta/rho 的正式投影公式仍未逆完。


## round 139：ambient=100 的映射探针 —— 100/255 更差、1.0 也差，当前 0.75 反而最好

`scene_lighting.ambient` 现在是默认 0.75（env NFS4_AMBIENT），并没有用 dump 的
`ambient.r/g/b=100`。试 NFS4_AMBIENT：0.39216 (=100/255) → MAE 37.75、1.0 → 35.23、
0.75（默认）→ **33.96 最好**。
→ 100 不是线性 /255 映射到 ambient；可能还有 ambient_color/sun 等耦合，先不改。


## round 140：draw 级对账工具 + 零售 Rvx 是 **CPU clip 之后**的顶点（新发现）

新增 `NFS4_RVX_DUMP=<tsv>`（`crates/nfs4-engine/src/lib.rs`，默认关闭）导出引擎
CPU 变换后的全部场景三角形：batch/texture/name/lod + 3 个 (screen x,y,z, world)。
新增 [tools/memory_recon/journal_cover.py](../tools/memory_recon/journal_cover.py)
读 NFS4JSTR + events.json，列出覆盖任意像素的 retail draw；加 `--rvx` 时并列引擎
三角形。4K 实测（`--x 1920 --y 400`）：

| 来源 | 覆盖该点的三角形 |
|---|---|
| retail journal | **2** 个：draw 8 天空（z 0.99930，tex None）、draw 53 tex 205（z 0.99847） |
| engine rvx | **8** 个：GRB1 tr:65（2，z 1.00018/1.00018）、GRB1（4，z 0.9919–0.9921）、MU11 tr:77 lod3（z 0.98911）、OVR2 tr:79 lod3（z 0.99079） |

→ 之前只盯 MU11；其实 **GRB1 的 6 个三角形也盖住该点**。retail 连 GRB1 都没画在这里。
→ 全量顶点边界对比（同帧 3840×2160）：

| 顶点集 | 数量 | x 越界 | y 越界 | z 范围 |
|---|---:|---:|---:|---|
| retail NFS4JSTR | 25,404 | **0** | **0** | 0.0 .. 0.999782 |
| engine NFS4_RVX_DUMP | 159,888 | 58,284 | 3,377 | −0.9151 .. 1.7170 |

**结论：零售 journal 里的 Rvx 已经过 CPU 视锥裁剪**（全部 x∈[0,3840]、y∈[0,2160]、
z∈[0,1)），我们的引擎却把未裁剪的 clip-space 结果直接交给 THRASH；结合
`thrash.wgsl` 的 `clamp(z,0,1)`，z>1 的几何不会被 GPU far-plane 裁掉。这是与
retail 的结构性差异（此前无剔除与 z>1 过滤探针都只是局部近似）。

本轮两个负结果（已回滚 probe，未改渲染行为）：

- `NFS4_NDC_Z_CULL` 按三角形「任一顶点 z∉[-1,1] 或 x/y 出屏即丢」过滤：仅 z
  条件时 4K MAE 仍 33.962757（z>1 的三角形被丢后画面不变：它们在屏外或被更近
  几何遮挡）；x/y 也加入后 33.9628→**80.39**（大量横跨屏幕边缘的合法几何被
  误伤）。→ 不能简单丢三角形，必须做真正的多边形裁剪。
- 下一步：按 retail 的裁剪语义在引擎里实现 clip-space 三角形裁剪（z∈[0,1] 等
  平面），然后用本工具对账 `(1920,400)` 的 8 个引擎三角形哪些应裁掉/缩减。
