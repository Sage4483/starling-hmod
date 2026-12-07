# starling-hmod

把 Starling（Horizon 0.9.0 / Android arm64）现在这套 native 模组，整套迁到 **WASM 沙箱**（`.hmod`）的工程仓库。

核心不是"写一个沙箱"，而是**把危险能力从模组里收回到宿主，做成服务**：模组只能发请求，宿主决定做不做、怎么做。

规划版 APK 与 native 补丁仍在 `Sage4483/starling-modlib`，本仓库只管 hmod 化本身。

## 版本基线

当前以 **Starling 0.9.0（arm64 / Android）** 作为样例基线，锚点只有一处：`config/base-version.toml`。
升级到更高版本时改这一个文件，再重跑 `tools/build-wasm.sh`；因为模组走的是 `mod_abi` 判定，
**内核升级不需要重编全部模组**——这正是本工程存在的理由。

## 现在仓库里有什么

| 目录 | 内容 |
|---|---|
| `crates/hmod-abi` | 沙箱里唯一的一扇门：`host_call` / `host_cap` 两个导入，手写编码，无 serde、无 std |
| `crates/hmod-host` | 宿主侧能力服务（blocks / net / aim / hud / render / persist / player / entity / camera / input / registry / item），含白名单、越界、频率校验 |
| `mods/*` | 14 个模组包（12 个原有模组 + 基岩破坏器 + EnderLink），每个含 `horizon-mod.toml`、`Cargo.toml`、`mod.rs`；**bridgingmod 暂缓**（见下） |
| `tools/` | `build-wasm.sh` 一键编译打包；`check_wasm_abi.py` ABI 闸门；`pack_hmod.py` 打包 |
| `dist/starling/*.hmod` | 已构建的 14 个包（0.6–2.6 KB） |
| `docs/` | 迁移台账 |

## 已经跑通的部分（可复核）

- 14 个模组全部编译到 `wasm32-unknown-unknown`，**零外部依赖**，体积 0.6–2.6 KB。
- ABI 闸门逐包校验：导入只有 `hmod.host_call` / `hmod.host_cap`，导出 `horizon_mod_abi` / `mod_init` / `mod_tick` / `memory`；任何越界导入（fs、env、时钟、std）直接让构建失败。
- 宿主服务 6 个单元测试通过：未授权拒绝、白名单外方块写不进、特殊破坏覆盖基岩与末地传送门框架、频率超限、联机先鉴权、未知服务/方法分开报错。

## 还没做的部分（照实说）

- 这些 hmod 目前是**契约版**：能力声明、请求路径、拒绝路径都通了，但渲染样式、UI 布局、扫描/寻路策略这些细节还没逐条对齐 native —— 属于 `docs/MIGRATION.md` 里的 M2/M3。
- 真机加载（把 `host_call` 接到 `horizon-mod-wasm` 上、把 std 塞回 APK）还没做，属于 M1。
- native 通道保持不动，功能对不齐就退回 native。

## 本轮明确不动的东西

- **bridgingmod**：不迁、不改、不打包。它的行为点在 `use_item` HEAD 上改朝向，属于"高危且强耦合渲染管线"的一类，等 blocks/aim 服务在真机上稳定后再单独开分支处理。
- **geckolib**：本仓库不涉及（它是动画库，跟 hmod 化无关）。
- native 通道整体保持不动。

## 签名与共存

本仓库出的包一律：**包名 `io.github.juanluci.starling.hmod` + 独立证书**，因此可以与现有的全模组包
（`io.github.juanluci.starling`）**同机共存安装**。只换签名不够——包名必须一起换，否则同包名不同证书会直接装不上。
补丁 `packaging/0003-hmod-variant.patch`（给上游 `build_apk.py` 加 `--hmod`）、发版自检脚本
`tools/verify_coexist.sh`、私钥纪律见 `docs/SIGNING-AND-COEXIST.md`。

## 换加载器（Starling → Sunrise）：预留，暂不启用

**当前不换。** 现在只做能力预留：`hmod-abi` 有 `sunrise` 编译开关（打开后 import 模块名切 `sunrise_host`，模组代码零改动），
但默认走 Starling、dist 只出 Starling 通道的包。

何时执行：等 Starling 实际升级 / 加载器真要换的那一刻，按 `docs/LOADER-PORTABILITY.md` 的清单走一遍即可。
前置条件没确认之前不做切换——最关键的一条是 Sunrise 必须真的开放 wasm 通道。

## 三条原则

- **能力服务化**：`blocks.break_special`、`net.join`、`aim.request` 这类服务由宿主实现，模组只能调用。
- **版本分层**：`mod_abi` 只在破坏签名时 +1；新增服务走 capability 增量，不破旧模组。
- **双轨保底**：native 不拆，任何 wasm 化失败的能力退回 native，不让功能倒退。

## 构建

```bash
cargo test -p hmod-host          # 宿主服务 + 拒绝路径
bash tools/build-wasm.sh         # 编译全部 hmod、过 ABI 闸门、打包到 dist/
```

CI（`.github/workflows/build.yml`）跑同一套命令，产物 `dist/*.hmod` 作为 artifact 上传。

## 阶段

| 阶段 | 内容 | 状态 |
|---|---|---|
| M0 | 导出宿主表面清单，标 native/wasm 可用性 | 进行中（见 `CAPABILITY-MATRIX.md`） |
| M1 | 打开 wasm 通道：std 塞回 APK、加载器跑通 | 未开始 |
| M2 | 三个高危服务落地（blocks / net / aim） | 服务骨架已可用，待接游戏侧 |
| M3 | 批量对齐模组的玩法细节（bridgingmod、geckolib 暂缓） | 契约版已完成 14 个 |
| M4 | 关 native 通道做对照回归 | 未开始 |

## 许可

本仓库是 Horizon（LGPL-3.0）/ Starling（MIT）的衍生工程：分发时必须给完整对应源码与可重建脚本，不得对 LGPL 部分附加限制。不打包任何 Mojang 资源，EOS SDK 二进制不进公开包（见 `NOTICE.md`）。
