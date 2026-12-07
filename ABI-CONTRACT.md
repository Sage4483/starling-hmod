# 我们的 ABI 契约（自建，不照抄 NCLR 的编号）

## 版本分层

| 层 | 字段 | 什么时候变 |
|---|---|---|
| 破坏性接口 | `mod_abi`（整数，起始 1） | 改签名、删字段、改 wire 布局 |
| 增量能力 | `capabilities[]`（字符串集） | 新增服务/方法，**不动 mod_abi** |
| 服务版本 | `service_version`（每服务一个） | 单个服务内部演进，旧模组按老版本调用继续可用 |

## 加载判定

```
client_abi = 宿主 mod_abi
mod_abi    = wasm 导出 horizon_mod_abi()   （缺失按 1）
if mod_abi != client_abi        -> 拒绝（提示用哪个 SDK 重编）
if !std_satisfies(mod.imports)  -> 拒绝（std 符号缺失）
if layout 不一致                -> 警告（不拒绝）
granted = manifest.capabilities ∩ user_grants
未授予的能力调用              -> 返回 Refusal::NotGranted（不静默）
```

## 两条铁律

1. **加能力不 bump**：新增 `capabilities` 与 `service_version` 是增量，旧模组不受影响；
2. **bump 必发 SDK**：`mod_abi` +1 时同步发新的 lock + std + 树，13 个模组一次性重编。

## 拒绝理由要可读

`Refusal` 里必须带：能力名、服务名、期望版本、宿主版本、修复建议（重编 / 换 SDK / 开授权）。
