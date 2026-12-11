# 引擎声元数据 `.ltb` / `.ctb`（反编译阶段成果）

对象：`DATA/CARS/<car>/CAR.VIV` 内的 `careng.ltb` / `careng.ctb`（每车各 8,552 B）。
解析器：`nfs4-assets::ltb`；工具：`nfs4-tools ltb-info <file>`。

## 文件头（32 字节，VERIFIED 结构）

| 偏移 | 内容（B911） |
|---|---|
| 0 | `CRDl` magic |
| 4 | u16 version = 2 |
| 6 | u16 flags = 0x6400 |
| 8..32 | 6 × u32 params：`0F0014, 1F4, C8, 280064, 12C, 64` |
| 32.. | 数据区（8,520 B） |

`params` 按 u16 展开：`[20, 15, 500, 0, 200, 0, 100, 40, 300, 0, 100, 0]`
——其中 **15** 与 BNK 的 15 个 slot 数一致，其余像 rpm/阈值（INFERRED）。

## 数据区前缀（slot 索引表，INFERRED）

| 文件 | 前 8 字节 |
|---|---|
| `careng.ltb` | `37, 38, 39, 40, 117, 118, 119, 120` |
| `careng.ctb` | `36, 38, 39, 40, 69, 70, 71, 72` |

两组都是**升序 slot 编号**，LTB 与 CTB 只在首尾略有差异——分别对应
“循环表（Loop Table）”和“交叉淡化表（Cross-fade Table）”的映射候选。

## 尚未确定

- 8,520 B 数据区的完整分段（每 slot 的循环点/增益/淡入淡出参数）；
- `params` 的精确语义（rpm 阈值/采样率/循环长度）；
- 需要结合 eacsnd 的 8 个回调与 `0x42FA90`（audioeng.c）的消费方式；
- 我们当前引擎声按 rpm 线性分 15 段是**合理近似**，仍非原版映射。

## 已落地

- `ltb.rs`：magic/version/flags/params/data + `slot_prefix()`/`params_u16()`；
- `ltb-info`：直接打印上述字段；
- 3 项单测（头解析、错误 magic、u16 展开）。
