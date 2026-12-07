# 许可与合规

## 继承

- Horizon 引擎：**LGPL-3.0** —— 分发需给完整对应源码 + 可重建脚本；不得附加额外限制。
- Starling 客户端：**MIT**（Copyright 2026 Ludovic Marie and the Horizon contributors）。
- 本仓库新增代码：建议 **MIT**（与上游兼容，不与 LGPL 冲突）。

## 不能进公开包的东西

| 物件 | 原因 | 做法 |
|---|---|---|
| Mojang / Microsoft 游戏资源（jar、assets、字体、纹理、音效） | EULA 禁止再分发 | 首次启动由设备从官方清单下载 |
| **libEOSSDK.so（含被 patch 过的版本）** | Epic 专有 SDK，改二进制与再分发均受限 | EnderLink 的 `net` 服务做成可选组件，用户自备或自行构建 |
| 官方图标 / "Minecraft 官方" 字样 | 商标 | 仅描述性提及 |

## 发版前 8 条

1. Release 挂 LGPL 全文 + `THIRD_PARTY_NOTICES`；
2. 附 commit / 补丁 / 构建脚本；
3. 脚本校验 APK 内无官方资源；
4. 逐个登记二进制来源与许可（adrenotools BSD-2、libc++ Apache-2.0 WITH LLVM、DXC NCSA/MIT…）；
5. 字体 / 光影 / 材质各自核许可；
6. 不用 official / 官方；
7. 不收费、不做"赞助解锁正版"；
8. 留投诉联系方式。
