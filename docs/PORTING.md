# 从反编译源码移植到 Rust 的规范

本文件约束“C 参考源码 → Rust”的写法。仓库的 Rust 必须是**地道、标准、可维护**的，
不是伪代码直译。

## 工作流（每个函数）

1. 在 `re/decompiled/all/` 找到目标函数（`<EA>_<name>.c`）；
2. 在 `re/ida/out/` 查调用者、字符串、xrefs；
3. 先写**行为说明**（输入/输出/副作用/边界），再写 Rust；
4. 用一个 `#[test]` 或集成校验固定行为（能用真实数据就用）；
5. 提交时在文档/PR 里记录原函数地址（`0x0055A580`）。

## Rust 书写规范

- **命名**：类型 `UpperCamelCase`，函数/变量 `snake_case`，常量 `SCREAMING_SNAKE_CASE`；
  与游戏概念对应（`VroadSample`、`TrackBlock`、`ThrashState`），不要 `struct S1`。
- **模块**：按领域拆 `mod`（`track/`、`car/`、`audio/`、`ui/`），单文件 >800 行就拆。
- **错误**：库层用 `thiserror` 定义具体错误，应用层用 `anyhow`；
  **禁止**在库代码里 `unwrap()/expect()`（测试除外）；解析函数返回 `Result`。
- **整数/浮点**：原版是 x86/x87；需要逐位一致的地方用 `f32` 并显式 `mul_add` 顺序，
  比较用与 `fcom/fnstsw/sahf` 等价的显式分支，不要依赖 NaN 传播。
- **unsafe**：只在 FFI/裸指针边界使用，必须写 `// SAFETY:` 说明；业务逻辑零 unsafe。
- **所有权**：优先借用（`&[T]`、`&str`），避免为“翻译 C”而滥用 `clone()`；
  资源句柄用 newtype（`TextureId(u32)`）而不是裸 `u32`。
- **状态**：把 C 的全局变量收敛进一个 `struct`（如 `GameState`），用 `&mut self`；
  不要新增 `static mut`。
- **日志**：`log` crate，结构化字段；错误路径给上下文。
- **配置**：只用 YAML（`serde`），不新增 INI。
- **测试**：纯函数单测 + 真实数据集成测试（`nfs4-tools verify` 子命令）；
  渲染改动附 `--screenshot`。
- **格式**：`cargo fmt`（见 `rustfmt.toml`）；`cargo clippy --workspace -- -D warnings`
  逐步收紧，新增代码不得引入新 warning。
- **文档**：公开项写 `///`，模块顶部写数据来源与对应原版地址。

## 类型恢复

- 先用 `#[repr(C)]` 结构按访问偏移建字段，字段名用语义名；
- 指针数组/跳转表用 `enum` 或 `match` 收敛；
- 位域用显式掩码函数（`fn lane_flag(tex: u16) -> bool`），不要 `union` 直译。

## 验收（DoD）

- `cargo build --workspace --locked`、`cargo test --workspace`；
- `cargo fmt --all -- --check`；
- 涉及渲染：`--screenshot` 与 `docs/images/reference/` 对照；
- 涉及资源：`nfs4-tools verify E:/NFS4` 全量通过；
- 文档：更新 `README.md` 状态矩阵与对应 `docs/` 说明。
