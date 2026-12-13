# 三平台验证（P5）

目标平台：Windows 10/11 x64、macOS 26+ Apple Silicon（KosmicKrisp ICD）、
Ubuntu 26.04+ x64（Mesa lavapipe 可用作无 GPU CI 的软件 Vulkan）。

**当前状态（诚实）**：Windows 11 + RTX 4090 已验证；macOS 26 / Ubuntu 26.04
**尚未在真机运行**，CI 配置已准备好但 GitHub 暂无 `macos-26`/`ubuntu-26.04`
公共 runner（见 `.github/workflows/ci.yml` 注释）。

## 一键验证脚本

```bash
scripts/verify_platform.sh /path/to/NFS4
```

依次执行：rustc/cargo 版本 → `cargo fmt --check` → `clippy -D warnings` →
`build --locked` → `test --locked` → `--selftest`（无 Vulkan 时跳过并告警）→
`nfs4-tools verify`（有游戏目录时）→ UK 截图写入 `target/platform.png`。

## Windows 10/11

- Vulkan 1.3+ 驱动（RTX 4090 已验证，API 1.4）；
- `scripts/verify_platform.sh E:/NFS4` 全绿为基线；
- 音频：`audio.enabled: true` 时用默认设备；无设备时自动降级为静音。

## macOS 26+（Apple Silicon）

1. 安装 **KosmicKrisp**（Mesa 的 Vulkan-on-Metal ICD）并确认
   `vulkaninfo --summary` 能列出设备；
2. 若使用 MoltenVK：设置 `VK_ICD_FILENAMES` 指向其 ICD JSON；我们的加载器
   （`load_vulkan_entry`）会优先 `libvulkan.1.dylib`，否则读 `NFS4_VULKAN_LIB`；
3. 构建：`cargo build --release --target aarch64-apple-darwin`；
4. 运行：`scripts/verify_platform.sh /Volumes/.../NFS4`；
5. 已知风险：MoltenVK 不支持部分格式/扩展；我们只要求 Vulkan 1.3 核心。

## Ubuntu 26.04+ x64

```bash
sudo apt install -y libvulkan-dev vulkan-tools mesa-vulkan-drivers \
  libsdl3-dev libasound2-dev
# 无 GPU 时强制软件 Vulkan：
export VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.x86_64.json
scripts/verify_platform.sh /path/to/NFS4
```

- CI 用 lavapipe 跑 `--selftest` 与截图回归；
- 真实 GPU 上用默认 ICD 再跑一次。

## 验收清单

| 项 | Windows | macOS 26 | Ubuntu 26.04 |
|---|---|---|---|
| build/test/clippy | ✅（本机） | ⬜ | ⬜ |
| `--selftest` | ✅ | ⬜（需 KosmicKrisp/MoltenVK） | ⬜（lavapipe） |
| `verify` 1,279 文件 | ✅ | ⬜ | ⬜ |
| UK 截图 | ✅ | ⬜ | ⬜ |
| 音频设备（SDL3） | ✅（dummy/真实） | ⬜ | ⬜ |
| A/V 漂移 ≤ 100 ms | ⬜（dummy 不可用） | ⬜ | ⬜ |

## CI 说明

`.github/workflows/ci.yml` 使用 `windows-latest`、`ubuntu-latest`、`macos-latest`
（GitHub 目前没有 26.04/26 的公共镜像）；目标 OS 的验证需：
- 自托管 runner（26.04 / macOS 26），或
- 本地按上表执行并附日志/截图。

## 音频 A/V 漂移（179 轮，Windows 11 + WASAPI）

| 项 | 值 |
|---|---|
| 设备 | SDL3 `wasapi`，48 kHz / 2ch / f32 |
| 回调 | `requested` = 960 帧（**帧数，不是字节**） |
| 混音帧率 | 约 144k 帧 / 3 s ≈ 实时 |
| max A/V drift | **12.4 ms / 17.1 ms**（连续两次 600 帧） |
| 周期日志 | `audio drift: ~25–37 ms`（每 120 帧） |

修复前同一测量为 **2176 ms**（回调按字节/8 产帧，设备欠载）。

## 交叉编译检查（181 轮，Windows 主机）

| 目标 | crate | 结果 |
|---|---|---|
| `x86_64-unknown-linux-gnu` | `nfs4-vfs` + `nfs4-assets` | ✅ `cargo check` 通过 |
| `aarch64-apple-darwin` | `nfs4-vfs` + `nfs4-assets` | ✅ `cargo check` 通过 |
| `x86_64-unknown-linux-gnu` | `nfs4-gfx` | ❌ 构建脚本（shaderc/cmake）需要目标工具链 |
| `x86_64-unknown-linux-gnu` | `nfs4-engine` | ❌ 依赖 SDL3 源码构建，需要 Linux 工具链 |

结论：纯 Rust 的格式/资源层已证明可跨目标编译；图形/音频/应用层需要目标平台
工具链（macOS: Xcode CLT + SDL3；Ubuntu 26.04: build-essential、cmake、libvulkan-dev、
SDL3 依赖），只能在实机验证——P5 仍未达标。

## 最终验收证据（198 轮，Windows 11 / RTX 4090）

```
verify_platform.sh E:/NFS4          exit 0（15 测试二进制、73 tests、selftest、verify、截图）
bnk-stats DATA/AUDIO                218 文件、6,998/6,998 变体、0 失败、219,880,565 样本
audio 700 帧（WASAPI）              max A/V drift 12.3 ms（阈值 100 ms）
git                                工作区干净；无任何游戏数据文件被跟踪
```

## 最终复测（197 轮）

```
verify_platform.sh E:/NFS4          exit 0
bnk-stats DATA/AUDIO                6,998/6,998 变体；219,880,565 样本
audio 700 帧（WASAPI）              max A/V drift 18.3 ms
uk_car 均值                         79/78/88 vs 参考 77/81/90（Δ 2.3/2.7/1.1）
```

## 2026-12-13 复验

```text
scripts/verify_platform.sh E:/NFS4   exit 0
cargo fmt --check                    OK
cargo clippy --workspace --all-targets  0 warnings
cargo test --workspace               73 tests passed
nfs4 --selftest --frames 14          PASS
nfs4-tools verify E:/NFS4            all parsers OK
```

## 2026-12-13 最终一致性检查（goal 56）

```text
git status                                     clean
git ls-files 游戏数据/二进制                     none
cargo build --workspace --locked               OK
cargo clippy --workspace --all-targets         0 warnings
cargo test --workspace                         73 tests passed
nfs4 --selftest --frames 14                    PASS
nfs4-tools verify E:/NFS4                      all parsers OK
scripts/verify_platform.sh E:/NFS4             exit 0
```
