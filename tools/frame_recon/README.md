# frame_recon — 从零售 dump + 抓帧重建 ready1 画面

这个目录把 `build/rdc/ready1.{xml,bin,rdc}` 变成一张 Vulkan 重放图。它是**研究/验收工具**，
不参与 `cargo run` 的游戏运行时，也不提交任何 EA 数据。

## 一条命令

```bash
python tools/frame_recon/reproduce.py
```

产物：

| 路径 | 内容 |
|---|---|
| `build/frame/ready1/frame.json` | XML 解析出的命令流、资源表、pipeline/render pass |
| `build/frame/ready1/vertices_0.bin` / `vertices_1.bin` | dump 里两块 4 MB 顶点环（第二块与参考同帧） |
| `build/frame/ready1/capture/images/*.bin` | 76 张纹理 + 4513 的线性 mip 链（RDOC initial contents） |
| `build/frame/ready1/capture/push_constants.json` | 60 字节 push 记录（含 `valid` 标记） |
| `build/frame/ready1/manifest.json` | 重放器输入（576 draw / 7 pipeline / 39 push） |
| `build/recon/frame_576.png` | 3840×2160 重建帧 |
| `build/recon/frame_2048.png` | 缩到参考尺寸的图 |
| 终端 | `compare.py` 的分区 MAE / SSIM / HUD 边框判定（PASS/FAIL） |

## 数据来源边界

| 数据 | 来源 | 说明 |
|---|---|---|
| 顶点、HUD 数值、draw 顺序、状态 | `ready1.bin` + `ready1.xml` | 第二块顶点环 `0x0B735000`；第一块是下一帧 |
| 纹理像素 | `ready1.rdc` 的 `Internal::Initial Contents` | GPU image 不在进程 dump 的可读地址；见 `docs/FRAME_RECONSTRUCTION.md` §1.2 |
| 着色器 | `crates/nfs4-tools/shaders/frame.wgsl` | 自己重写，`build.rs` + naga 离线编译成 SPIR-V；不读零售驱动着色器 |
| 参考 | `build/rdc/thumb1.png` | 2048×1152 RenderDoc 缩略图 |

## 分步

```bash
python tools/frame_recon/extract_frame.py      # XML + dump -> frame.json + 顶点环
python tools/frame_recon/rdc_extract.py        # RDOC 原生解压 -> capture/ 纹理/descriptor/push
python tools/frame_recon/build_manifest.py     # 合并成 manifest.json
cargo run -p nfs4-tools --bin frame_replay -- \
    --manifest build/frame/ready1/manifest.json \
    --out build/recon/frame_576.png
python tools/frame_recon/compare.py
```

`extract_frame.py` 会自检：576 draw、16926 顶点、firstVertex 连续、尾部覆盖四边形签名。
`build_manifest.py` 会自检 39 条有效 push、7 条 pipeline、85 个 descriptor set。
`frame_replay` 只读 manifest + 仓库内自写 SPIR-V，不含任何 NFS4 格式知识，也不读零售驱动着色器。

## 已知差异

- HUD 左 MAE 4.42（Lanczos）/ 4.31（bilinear），主要是 4K→2048 缩略图重采样；
  边框几何 ≤1 px。全 nearest 采样反而升到 5.42，当前 linear 是对的。
- overlay pass 已按零售结构做成单独 1-sample pass（loadOp=LOAD，采样全透明 4513），
  576 draw 全执行；输出与仅主 pass 的 575 draw 逐字节相同。
- `thumb1.png` 是缩略图；整图 MAE 只作趋势，分区 MAE 与几何是主判据。
