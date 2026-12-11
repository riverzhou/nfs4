# TR.INI → 全局结构映射（从反编译源码提取）

来源：`re/decompiled/all/004C70A0_sub_4C70A0.c`（0x4C70A0，赛道 INI 加载器），
由 `tools/analysis/ini_globals.py` 生成。全局区约 `0x7C84A0..0x7C85E0`，
对应原版的 TrackEnv/Strip/Clouds/Fog/Light 结构；Rust 侧 `TrackEnv` 目前只覆盖其中 9 个字段，
其余按需扩展。

| # | section sym | key sym | global | fmt | type |
|---|---|---|---|---|---|
| 0 | `aStrip_0` | `aHrzmirror` | `dword_7C84A8` | `%d` | `i32` |
| 1 | `aStrip_1` | `aHrzhaspmx` | `flt_7C84AC` | `%f` | `f32` |
| 2 | `aStrip_2` | `aHrzbottomyoff` | `flt_7C84B0` | `%f` | `f32` |
| 3 | `aStrip_3` | `aHrzgouraudheig` | `flt_7C84B4` | `%f` | `f32` |
| 4 | `aStrip_4` | `aHrzgouraudmidd` | `flt_7C84B8` | `%f` | `f32` |
| 5 | `aStrip_5` | `aHrzpmxtop` | `flt_7C84BC` | `%f` | `f32` |
| 6 | `aStrip_6` | `aHrzpmxbottom` | `v122` | `[%d,%d,%d]` | `[u8;3]` |
| 7 | `aStrip_9` | `aHrzearthtopcol` | `v142` | `[%d,%d,%d]` | `[u8;3]` |
| 8 | `aStrip_10` | `aHrzearthbotcol` | `v143` | `[%d,%d,%d]` | `[u8;3]` |
| 9 | `aStrip_11` | `aHrzskytopcolor` | `v144` | `[%d,%d,%d]` | `[u8;3]` |
| 10 | `aStrip_12` | `aHrzfradius` | `flt_7C857C` | `%f` | `f32` |
| 11 | `aStrip_13` | `aHrzangle` | `dword_7C8580` | `%d` | `i32` |
| 12 | `aClouds` | `aCloudtype` | `dword_7C8584` | `%d` | `i32` |
| 13 | `aClouds_0` | `aCloudbright` | `dword_7C858C` | `%d` | `i32` |
| 14 | `aClouds_1` | `aCloudvariance` | `flt_7C8588` | `%f` | `f32` |
| 15 | `aClouds_2` | `aCloudnimbus` | `dword_7C8590` | `%d` | `i32` |
| 16 | `aClouds_3` | `aCloudfog` | `dword_7C8594` | `%d` | `i32` |
| 17 | `aClouds_4` | `aCloudvisualhei` | `dword_7C85D8` | `%d` | `i32` |
| 18 | `aClouds_5` | `aWindspeed` | `dword_7C85DC` | `%d` | `i32` |
| 19 | `aClouds_6` | `aWinddir` | `flt_7C85B8` | `%f` | `f32` |
| 20 | `aClouds_7` | `aCloudyoffset` | `flt_7C85BC` | `%f` | `f32` |
| 21 | `aClouds_8` | `aCloudheight` | `flt_7C85D0` | `%f` | `f32` |
| 22 | `aClouds_9` | `aClouduscale` | `flt_7C85D4` | `%f` | `f32` |
| 23 | `aLightning` | `aLightningchanc` | `dword_7C85E4` | `%d` | `i32` |
| 24 | `aFog` | `aFogcolor` | `v152` | `[%d,%d,%d]` | `[u8;3]` |
| 25 | `aFog_0` | `aFogdensity` | `flt_7C85E8` | `%f` | `f32` |
| 26 | `aFog_1` | `aFoghorizon` | `dword_7C85F4` | `%d` | `i32` |
| 27 | `AppName` | `aStartslice` | `v137` | `[%d,%d,%d]` | `[u8;3]` |
| 28 | `AppName` | `aCenterslice` | `v134` | `[%d,%d,%d]` | `[u8;3]` |
| 29 | `AppName` | `aEndslice` | `v139` | `[%d,%d,%d]` | `[u8;3]` |
| 30 | `aWeather` | `aType` | `dword_8B1BB0` | `%d` | `i32` |
| 31 | `aWeather_0` | `aStartslice_0` | `dword_8B1BB4` | `%d` | `i32` |
| 32 | `aWeather_1` | `aEndslice_0` | `word_8B1BB8` | `%d` | `i32` |
| 33 | `aWeather_2` | `aFade` | `dword_8B1BBC` | `%d` | `i32` |
| 34 | `aWeather_3` | `aStaytimeon` | `dword_8B1BC0` | `%d` | `i32` |
| 35 | `aWeather_4` | `aFadetimeoff` | `dword_8B1BC4` | `%d` | `i32` |
| 36 | `aWeather_5` | `aStaytimeoff` | `dword_8B1BC8` | `%d` | `i32` |
| 37 | `aWeather_6` | `aFadetimeon` | `dword_8B1BAC` | `%d` | `i32` |
| 38 | `aLight` | `aAmbientred` | `dword_5BA2F4` | `%d` | `i32` |
| 39 | `aLight_0` | `aAmbientgreen` | `dword_5BA2F8` | `%d` | `i32` |
| 40 | `aLight_1` | `aAmbientblue` | `flt_7C8AAC` | `%f` | `f32` |
| 41 | `aLight_2` | `aLighttheta` | `dword_7C8AB0` | `%f` | `f32` |
| 42 | `aLight_3` | `aLightrho` | `v145` | `[%d,%d,%d,%d]` | `[%d,%d,%d,%d]` |
| 43 | `aLight_4` | `aCarshadow` | `v145` | `[%d,%d,%d,%d]` | `[%d,%d,%d,%d]` |
| 44 | `aSpecial` | `aMeteor` | `v149` | `[%d,%d,%d]` | `[u8;3]` |
| 45 | `aSpecial_0` | `aFlare` | `v149` | `[%d,%d,%d]` | `[u8;3]` |
| 46 | `aSpecial_1` | `aFireworks` | `flt_7C8AB8` | `%f` | `f32` |
| 47 | `aSun` | `aHassun` | `flt_7C8AA4` | `%f` | `f32` |
| 48 | `aSun_0` | `aAngletheta` | `flt_7C8AA8` | `%f` | `f32` |
| 49 | `aSun_1` | `aAnglerho` | `flt_7C8A94` | `%f` | `f32` |
| 50 | `aSun_2` | `aRadius` | `dword_7C8A98` | `%d` | `i32` |
| 51 | `aSun_3` | `aRotates` | `dword_7C8A9C` | `%d` | `i32` |
| 52 | `aSun_4` | `aAdditive` | `dword_7C8AA0` | `%d` | `i32` |

53 entries
