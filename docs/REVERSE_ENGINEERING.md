# 逆向方法：完整反编译优先

结论：**先把 `nfs4.exe` 完整反编译成可读 C 参考源码，再按模块写 Rust**，比“边猜格式边近似实现”更可靠。
这是本仓库当前的主路线；已有的 SDL3/Vulkan/THRASH/资产解析层保留为平台底座。

## 为什么不是静态重编译

| 方案 | 优点 | 代价 |
|---|---|---|
| **Hex-Rays 全量反编译（采用）** | 语义可读、可逐函数对照、立即能指导 Rust | 非可编译工程，类型/全局需人工补 |
| 静态重编译（NFS3 路线） | 行为保真、可做 oracle | 工程巨大，仍要写 HLE，调试链长 |
| 纯 HLE 猜测（之前做法） | 上手快 | 保真度差，反复返工 |

## 流水线

1. **反编译全部函数**
   ```bash
   idat.exe -A -Lre/decompiled/ida.log \
     -S"tools/ida/decompile_all.py" re/ida/bin/nfs4.exe.i64
   ```
   产物（**不入库**，见 `.gitignore`）：
   - `re/decompiled/all/<EA>_<name>.c`：每个函数一个文件；
   - `re/decompiled/manifest.json`：地址/名称/文件/成功与否。

2. **模块图谱**
   ```bash
   python tools/analysis/module_map.py
   ```
   - 关键词打分 + 调用图一跳传播；
   - 输出 `re/decompiled/modules.json` 与 [MODULE_MAP.md](MODULE_MAP.md)。

3. **按模块移植到 Rust**（顺序）
   1. `files`（VIV/QFS/路径）——已有，按反编译源码核对；
   2. `renderer`（THRASH）——对照 AZHS 的 DX7 渲染器与 `docs/THRASH_API.md`；
   3. `track`（FRD/VRoad/绘制）；
   4. `car`（FCE/carp/物理）；
   5. `audio`（BNK/ASF/混音）；
   6. `ui`（MNU/TEXT/HUD）；
   7. `ai` / `physics` / `net`。

4. **每个模块的验收**
   - 行为与参考源码逐函数对照（在 PR/文档里列出地址）；
   - `cargo test`、`--selftest`、`verify`、截图；
   - 与 `docs/images/reference/` 真机截图对照。

## 读反编译源码的注意事项

- **Watcom 调用约定**：参数在寄存器（eax/edx/ecx/ebx），Hex-Rays 的 `__userpurge` 只是近似；
  以 `ret N` 与寄存器使用为准。
- **x87**：`fld/fmul/fstp` 与 `fcom; fnstsw; sahf` 比较模式要保留；Rust 用 `f32/f64` 时注意
  舍入与比较顺序（OpenNFS 的 `OriginalFloat.h` 可参考）。
- **全局数据**：`.data/.bss` 的地址（如 `dword_853B5C`）需在 Rust 侧建等价结构；
  IDA 的类型恢复不完整，先按访问模式建 `#[repr(C)]` 结构再逐步收敛。
- **间接调用/跳转表**：反编译可能显示 `sub_XXX(...)` 或函数指针；结合 `callgraph.json` 与
  `names.json` 还原虚表/回调。
- **字符串线索**：`re/ida/out/strings.json` 是模块归属与错误路径的最佳索引。
- **法律**：反编译产物是零售二进制的衍生内容，**只保存在本机 `re/decompiled/`，不提交**；
  仓库只提交脚本、索引与人工撰写的文档。

## 与 AZHS 的分工

- AZHS 提供 **THRASH 渲染器/eacsnd 的等价实现**，是 renderer/audio 模块的首要对照；
- 反编译源码提供 **游戏侧逻辑**（赛道/车辆/菜单/物理/AI/网络）；
- 两者冲突时，以原版二进制行为为准，并在 `docs/THRASH_API.md` 记录差异。
