# 架构：capability host

## 三层

```
┌───────────────────────────────────────────┐
│ 游戏内核（Horizon / Starling 0.9.0）        │  ← 唯一能做"真事"的地方
│  ├ 引擎服务（blocks / net / aim / hud …）   │
│  └ horizon-mod-wasm：加载、隔离、wire       │
├───────────────────────────────────────────┤
│ 宿主服务层（本仓库新增）                     │  ← 危险逻辑集中在这里
│  ├ blocks：受控写方块、特殊破坏（基岩/框架）  │
│  ├ net：联机隧道代理（EnderLink 在宿主内）    │
│  ├ aim：准心探边/重瞄（bridging 的策略在这）  │
│  ├ hud / render：批量绘制指令，节流           │
│  └ persist：cap-std 受限目录读写             │
├───────────────────────────────────────────┤
│ 模组（.hmod，WASM 沙箱）                     │  ← 只有策略、没有权限
└───────────────────────────────────────────┘
```

## 加载流程

1. 扫 `mods/` 下 `.hmod`，读 manifest（`id` / `api` / `capabilities`）；
2. 读 manifest 的 `capabilities`，与用户授权（设置页开关）取交集 → 得到本次授予的能力集；
3. 读 wasm 导出 `horizon_mod_abi`，与宿主 `mod_abi` 比较：
   - 不相等 → 拒绝，日志写明"需要 abi X 的 SDK 重编"；
   - 相等 → 过；
4. 校验符号层：模组 wasm 的 `env` 导入必须被 APK 内置的 `horizon-wasm-std.wasm` 满足，否则拒绝；
5. `layout` 哈希不一致 → 只记警告；
6. 建实例（一份线性内存），注册 hook，按能力挂服务句柄。

## 服务契约（示例，签名在 M2 定稿）

```
host.blocks.get(pos) -> Option<BlockView>              // world_read
host.blocks.set(pos, state) -> Result<(), Refusal>     // world_write（服务侧二次校验）
host.blocks.request_break_special(pos, kind) -> bool   // 服务内实现：活塞破基岩/破框架
host.net.join(code) / host.net.state()                 // net
host.aim.request(Profile) -> AimToken                  // aim：宿主算，模组只描述策略
host.hud.line(a, b, color)                             // hud_draw，按帧合并指令
host.persist.read(key) / write(key, bytes)             // persist，cap-std 受限
```

规则：**能"请求"的，绝不给"直接改"**。`set` 也走服务侧白名单 + 频率限制。

## 隔离与失败

- 模组 trap（panic / 越界 / 超时）→ 该模组卸载，游戏继续跑，日志一条 refusal；
- 每次跨界调用有指令预算与栈深上限；
- 服务侧对参数做范围校验（坐标、半径、频率），拒绝理由回给模组而不是静默失败。

## 性能预算

- 跨界调用按"次"计成本：普通事件类调用 ≈ 微秒级，可接受；
- 每帧绘制不要一次一个方块，改成**批量指令缓冲**（`hud.batch` / `render.batch`）；
- 服务侧做节流：HUD 类最多 20 Hz，方块查询走同 tick 缓存。

## 线程与侧别

- `ServerHost` / `ClientHost` 分开暴露，模组拿不到对面那侧的方法（编译期就拦住）；
- 网络回调跑在网络线程，触碰世界必须切回主 tick（服务内部做，不暴露给模组）。
