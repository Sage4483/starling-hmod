# Starling Mod Host

把 Starling（Horizon 0.9.0 / Android arm64）现有的 13 个 native 模组，迁到 **WASM 沙箱**（`.hmod`）的工程仓库。

核心不是"写一个沙箱"，而是**把危险能力从模组里收回到宿主，做成服务**，模组只发请求。

## 目标

1. 模组不再跟内核版本绑定：客户端改玩法/修 bug 不重编模组，只按 `mod_abi` 判断兼容；
2. 三个 native 特权的模组（bridging / 基岩破坏器 / EnderLink）也能 hmod 化 —— 靠宿主内建服务，不靠开放裸能力；
3. 危险逻辑只写一份、只在一个地方审计；模组崩了不带走游戏。

## 三条原则

- **能力服务化**：`host.blocks.break_special(pos)`、`host.net.join(code)`、`host.aim.request(profile)` 这类"服务"由宿主实现，模组只能调用，不能自己实现。
- **版本分层**：`mod_abi` 只在破坏签名时 +1；新增服务/能力走 capability 增量，不破旧模组。
- **双轨保底**：native 通道不拆，任何 wasm 化失败的能力退回 native，不让功能倒退。

## 阶段

| 阶段 | 内容 | 验收 |
|---|---|---|
| M0 | 摸清宿主表面：导出 `Host`/`ServerHost`/`ClientHost` 方法清单，标 native/wasm 实现状态 | 一张可核对的矩阵，无"猜"的条目 |
| M1 | 打开 wasm 通道：std 塞回 APK、加载器跑通、`verify_mod` 过 | 一个空 hmod 在真机被加载，日志可见 |
| M2 | 能力服务三件套：`blocks` / `net` / `aim` | bridging、基岩破坏器、EnderLink 的逻辑能在服务上调起来 |
| M3 | 批量迁移 10 个普通模组（按矩阵档位排序） | 每个都有 verify 输出 + 真机截图 |
| M4 | 关掉 native 通道做对照，确认无功能倒退 | 13 个功能逐条回归 |

## 许可与合规

- 本仓库是 Horizon（LGPL-3.0）/ Starling（MIT）的衍生工程：**分发时必须给完整对应源码与可重建脚本**，不得对 LGPL 部分附加限制。
- 不打包任何 Mojang 资源；EOS SDK 二进制不进公开包（见 `NOTICE.md`）。
