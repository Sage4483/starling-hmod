# 换加载器：Starling → Sunrise（预案，当前不启用）

> 状态：2026-12-08 按用户要求**暂不切换**。本文只是预案与清单，等 Starling 更新/换加载器时再执行。

结论先说：**模组本体不用重写，换的是一层薄适配。** 我们所有 `.hmod` 只认三样东西——导入模块名、两个函数签名、
manifest 里的能力声明。其余（宿主服务、拒绝路径、白名单、频率限制）全在宿主侧，跟着宿主走。

## 到底耦合在哪

| 环节 | Starling（现状） | 换 Sunrise 要动什么 | 谁改 |
|---|---|---|---|
| import 模块名 | `hmod` | `sunrise_host`（已做成编译开关：`--features hmod-abi/sunrise`） | ABI，1 行 |
| 入口签名 | `host_call(u32,u32,ptr,u32,ptr,u32)->i64`、`host_cap(ptr,u32)->u32` | 若 Sunrise 的 guest 接口签名不同，加一层 trampoline | ABI，1 个函数 |
| 入口导出 | `horizon_mod_abi` / `mod_init` / `mod_tick` | 若 Sunrise 换名（如 `sunrise_mod_abi`），在模组框架层加别名导出 | 模组框架，1 处宏 |
| manifest | `horizon-mod.toml`（id/api/mod_abi/capabilities） | 字段名可能不同，做一份映射表 | 打包层 |
| 目录与开关 | `horizon-mods/` + `horizon-mods.txt` 的 `mod.<id>:true` | 按 Sunrise 的实际约定改 | 打包层 + 文档 |
| 宿主分发 | `Sandbox::dispatch` 挂到 `horizon-mod-wasm` 的 `host_call` 导出 | 挂到 Sunrise 的等价位置 | 宿主，1 个入口 |

**不动的**：15（现在 14）个模组的业务代码、能力枚举、编码格式、拒绝码、测试。

## 已经预留好的部分（不启用）

- `hmod-abi` 加了 `sunrise` feature（默认关闭）：打开它，import 模块名变 `sunrise_host`，其余契约一字不改。
- `tools/build-wasm.sh` 支持 `LOADER=starling|sunrise`（默认 starling），产物分目录、`target/` 也分目录——避免两套产物互相覆盖（这坑踩过一次，已修）。
- `tools/check_wasm_abi.py` 同时放行 `hmod.*` 和 `sunrise_host.*` 两组导入，越界仍直接卡构建。

## 换之前的三个前置条件（要先确认，不能猜）

1. **Sunrise 的加载器到底开不开 wasm**。上游 Horizon 有 WebAssembly 模组通道（`horizon-mods/`），
   但 Starling 自 2026-11-20 起主动不跑 wasm；Sunrise 若照抄这个决定，`host_call` 就没人接。
2. **Sunrise 给不给 guest 一个 host 接口**。没有等价接口，就得在它的加载器里加导出（要求它开源可改）。
3. **它的 mod_abi 机制是否存在**。没有 abi 字段，就只能靠"符号层能对上就加载"这种裸判定，兼容性会退步。

## 切换动作清单（确认上面三条后按顺序做）

```
1. 拿到 Sunrise 加载器源码，定位它调 guest 的位置（等价于 horizon-mod-wasm 的 host_call 导出）
2. 把 Sandbox::dispatch 接到那个位置，保持 (service, method, req, out) 四元组不变
3. LOADER=sunrise bash tools/build-wasm.sh  → dist/sunrise/*.hmod
4. 真机装 3 个包验证：gamma（最简单）、veinminer（读写）、bedrock_breaker（高危服务）
5. 通过后全量 14 个，再补 bridgingmod 的独立分支
```

## 风险

- 如果 Sunrise 把 wasm 关掉：这套 hmod 在它上面跑不起来，只能退回 native；那就等于本工程白做一层，得重新谈要不要给它加通道。
- 如果 Sunrise 的 guest 接口是"每帧回调式"而不是"请求式"：适配层要加一次状态映射，工作量从 1 天变 3 天量级。
