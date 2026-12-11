# IDA Pro 9.4 无头逆向流水线

本项目的所有静态分析都用 **IDA Pro 9.4 无头模式**（`idat.exe -A -S...`）完成，
产物在 `re/ida/out/`，可复现。零售 exe 与 `.i64` **不提交**（`.gitignore`）。

## 1. 一次全量分析

```bash
# 需要把自有游戏的 nfs4.exe 放到 re/ida/bin/（已 gitignore）
"/c/Program Files/IDA Professional 9.4/idat.exe" -A \
  -S"D:\GitHub\nfs4\tools\ida\export_re.py" \
  -L"D:\GitHub\nfs4\re\ida\out\ida.log" \
  "D:\GitHub\nfs4\re\ida\bin\nfs4.exe"
```

耗时约 60–90 s（2 MB、Watcom C++、6.4k 函数）。产出：

| 文件 | 内容 |
|---|---|
| `meta.json` | imagebase `0x400000`、入口 `0x55A580` 之前/之后的段布局、PE 入口 |
| `imports.json` | 10 个模块：KERNEL32(122)、USER32(52)、WSOCK32(25)、WINMM(11)、ADVAPI32(5)、VERSION(3)、DDRAW(2)、GDI32(2)、DINPUT(1)、SHELL32(1) |
| `functions.json` | 6,369 个函数（ea/end/size/name/flags） |
| `callgraph.json` | 14,160 条函数级调用边 |
| `strings.json` | 5,932 条字符串（ea/type/length） |
| `names.json` | 8,683 个符号 |
| `pseudocode/` | 80 个种子函数的 Hex-Rays C 代码（按字符串关键词筛选） |
| `summary.md` | 人读摘要 |

**关键结论**（详见 `docs/research/repo-survey-nfs4.md`）：

- 二进制哈希与 OpenNFS 研究的 4.50 一致（SHA-256 `17a0f96c…b762980`），
  其 188 个物理地址中有 11 个已在本库中逐一核对存在。
- 渲染驱动加载器在 `0x0055A580`；33 个 `_THRASH_*@N` 名字字符串位于
  `0x005AA4C0..0x005AA770`；`ThrashDriver`/`\thrash.ini`/`THRASH` 位于 `0x0059A770` 附近。
- 游戏只解析 **33** 个 THRASH 导出（另有 14 个 DX7/Mod 兼容入口存在于驱动侧，游戏不用）。
- 加载链：`nfs4.ini [NFS4] ThrashDriver`（默认 `dx6`）→
  `drivers\<name>\thrash.ini` → `SetDllDirectoryA` → `LoadLibraryA(File)` →
  33 次 `GetProcAddress` → `setstate(31,104)` → `about()`；
  `THRASH_DRIVERNAME` 环境变量可覆盖。

## 2. 复用数据库做批量查询

`re/ida/bin/nfs4.exe.i64` 已生成。**不要**每次重新自动分析；`idat -A -S` 打开旧库
只需几秒到十几秒。

```bash
IDAT="/c/Program Files/IDA Professional 9.4/idat.exe"
DB="D:\GitHub\nfs4\re\ida\bin\nfs4.exe.i64"

# 字符串 + 引用
"$IDAT" -A -Lbuild/q.log -S"D:\GitHub\nfs4\tools\ida\query.py str ThrashDriver" "$DB"
# 函数信息 / 反编译
"$IDAT" -A -Lbuild/q.log -S"D:\GitHub\nfs4\tools\ida\query.py dec 0x55A580" "$DB"
# 调用者 / 数据引用
"$IDAT" -A -Lbuild/q.log -S"D:\GitHub\nfs4\tools\ida\query.py xrefs 0x5AA4C0" "$DB"
```

注意：IDA 无头模式下 stdout 常被重定向到 `-L` 日志，**结果看日志文件**。

脚本契约（`tools/ida/*.py`）：

1. `ida_auto.auto_wait()` 先等自动分析完成；
2. 读参数用 `idc.ARGV[1:]`；
3. 每个查询块 `try/except`，单点失败不能终止批处理；
4. 输出 JSON 到 `re/ida/out/` 或打印到日志；
5. 以 `idc.qexit(0)` 结束，否则 IDA 不会退出。

## 3. 当前已导出的种子函数

`export_re.py` 以字符串引用为种子（`thrash/viv/file/track/car/render/...`），
反编译 80 个函数。常用入口：

- `sub_55A580` — THRASH 加载器；
- `sub_504BDC`— `ThrashDriver` 字符串引用点（配置读取）；
- `docs/THRASH_EXISTING_DRIVER.md` 记录的 `vulkana.dll` 导出/关键函数；
- `tools/research/out/vulkana_ida/pseudocode/` — 现成 Vulkan 驱动的 136 个反编译文件。

## 4. 下一步反编译目标（按价值）

1. **赛道绘制路径**：搜索 `THRASH_drawtrimesh` 的调用者，向上追 UV 生成
   （`FRD` 无 UV，原版在绘制前算），目标是把 `nfs4-engine` 的平面投影换成原版公式。
2. **eacsnd 混音契约**：`Serve()`、`AcquireSoundData` 回调、环形缓冲/语音分配，
   对应 `docs/THRASH_API.md` 之外的音频 API。
3. **`.MNU`/`TEXT` 消费方**：菜单布局与本地化字符串索引。
4. **车辆物理**：用 OpenNFS 的 188 个地址做交叉验证，逐函数对照 x87 行为。

## 5. 常见坑

- **旧 `.i64` 与 stale 状态**：脚本报 “Failed to initialize IDA as library” 时，
  删掉 `*.i64` 重新分析，或确认没有另一个 IDA 进程占用。
- **`.idata` 被当作只读段**：反编译会有 “data references replaced by constants” 警告，
  对 import thunk 分析通常无害。
- **IDA MCP 插件**在 `idat -A -S` 下不能工作（主线程被脚本占用）；需要交互时开
  GUI `ida.exe -S...`，批量任务坚持纯脚本。
- **Watcom 调用约定**：内部函数不是 stdcall；分析参数时以 `ret N`/寄存器使用为准，
  不要套 MSVC 习惯。
- **字符串在 `.data`**：很多是运行时拼接格式串（`%s%s.viv`），别只按完整路径搜索。
