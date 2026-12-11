# 绘制调用链（从主循环出发）

方法：对全部反编译源码统计 `dword_9E7Fxx`（THRASH 全局指针）引用，再从
`0x5113E0` 沿调用图 BFS 7 跳；输出命中函数与路径深度。脚本逻辑见本轮提交说明。

## 结论

主循环 7 跳内可达 **784 个函数**，其中 33 个直接调用 THRASH 绘制/呈现入口。
分类如下：

| 函数 | 调用的 THRASH 入口 | 角色（推断） |
|---|---|---|
| `0x51A120` | `clip@16` (`0x9E7FCC`) | **裁剪矩形包装**：先把 x1/y1/x2/y2 夹到屏幕（`dword_8539F8/FC`），写 `dword_853A00..0C`，再调 clip |
| `0x4D09B0`、`0x4D0D20`、`0x4D3250`、`0x4D3CF0`、`0x4D5370`、`0x4D6080` 等 | `drawquad@16` (`0x9E7FEC`) | 2D 四边形（HUD/前端/菜单），坐标多为 224×144 基准 |
| `0x4549C0` | `drawtrimesh@12` (`0x9E7FC4`) | **唯一直接调用 drawtrimesh 的函数**：逐顶点计算 alpha（stride 32，+8 写值，+12 对比 1.0f，+20/+15 标志位）后整批提交 |
| `0x46CA20` | `readrect` (`0x9E7FC0`) | 截图/读回 |
| `0x46CF60`/`0x46CF80`/`0x46CE10` | `sync@4`/`flushwindow`/`pageflip`/`window` | 呈现与同步（见 FRAME_LOOP.md） |

## 0x4549C0 的顶点语义（待确认）

反编译显示它以 **32 字节 stride** 遍历索引数组（每 3 个索引一个三角形）：

- `+8`  float：本函数写入（`1.0 - field(+12)` 或 0.0）；
- `+12` float：与 `1.0f`（0x3F800000）比较；
- `+15` signed byte、`+20` byte：标志/颜色分量。

这与 THRASH `Rvx` 的 `x,y,z,rhw,color,specular,u,v` 布局**不完全吻合**（说明游戏内部
还有一层顶点结构，提交前才转换成 Rvx，或该函数处理的是特殊效果网格）。下一步需要
反编译它的调用者（车辆/道具/透明物体）确认。

## 未解决

- **赛道多边形绘制入口**尚未定位：`drawtrimesh` 只有一个直接调用者（0x4549C0），
  说明赛道更可能走 `drawtri`/`drawquadmesh`/`drawtristrip`，或经 `0x573950`/`0x573B40`
  这类 THRASH 代理函数；
- 下一步优先反编译 `0x4549C0` 的调用者与 `0x573950`（代理表），再回溯赛道块/纹理批。

## round 67：0x4549C0 定论

反编译全文仅 81 行：它按顶点字段（`+12` 深度、`+15`/`+20` 标志）计算透明度后，
直接调用 `_THRASH_drawtrimesh@12(count, vertices, indices)`，**没有任何
setstate/纹理/剪裁调用**。因此：

- 0x4549C0 是**通用透明网格提交器**（车辆/道具淡入淡出），不是赛道绘制入口；
- 赛道绘制必然走 `drawtri`/`drawquadmesh`/`drawtristrip` 等其他入口
  （调用者需继续从 `0x573950` 代理表与 7 跳可达函数中筛）。
- 标线若有独立绘制，也不会经此函数；ROAD_MARKINGS 的“ZR 贴片内烘焙”假设仍是主线。

## round 68：drawtri / drawquadmesh 候选调用者

- `drawtri@12` (`0x9E7FC8`)：`0x4543D0`、`0x4D3CF0`（前端/HUD 区域）；
- `drawquadmesh@12` (`0x9E7FD0`)：`0x455C30`、`0x4D0D20`、`0x4D2960`、`0x4D2F10`、`0x4D5370`。
- 抽查 `0x455C30` 与 `0x4549C0` 结构相同（count/vertices/indices + 逐顶点 alpha），
  同属透明网格提交器；`0x4D*` 多为前端/HUD。

结论：赛道不透明主绘制很可能通过 `drawtristrip`/`drawtri` 的**其他**调用点，
或 `0x573950` 槽位表代理之外的函数；下一步优先查 `0x4D2F10`（非 HUD 坐标的
quadmesh 提交）与 `drawtristrip` 调用者。
