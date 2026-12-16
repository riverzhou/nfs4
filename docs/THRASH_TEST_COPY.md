# 零售驱动测试副本（不改 E:\NFS4）

`tools/research/make_test_copy.cmd` 会创建 `build/game_test/`：

- 复制 `nfs4.exe`、`eacsnd.dll`、`drivers/`；
- `DATA` 用 junction 指向 `E:\NFS4\DATA`（只读，不复制 500MB）；
- `SAVEDATA` 复制一份可写；
- `nfs4.ini` 写 `NoMovies=1`，跳过 MAD 片头，直接进菜单；
- 启动：

```bat
set THRASH_DRIVERNAME=D:\GitHub\nfs4\target\i686-pc-windows-msvc\release\nfs4_thrash_driver.dll
build\game_test\nfs4.exe
```

用途：

- 绕过尚未修好的 MAD overlay，稳定测试菜单/选车/赛道；
- 不改原版安装；
- 最终做片头时把 `NoMovies` 改回 0 即可。
