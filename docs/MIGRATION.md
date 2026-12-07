# 迁移台账（native → hmod）

一列是"原来在 native 里怎么干"，一列是"沙箱里改成怎么请求"。凡是 native 能直接拿到指针/事件的地方，
hmod 版一律降级成"发请求 + 宿主执行"，这是本工程的核心取舍。

| # | 模组 | native 里的实现形态 | hmod 版请求的能力 | 行为差异（必须写进发版说明） |
|---|---|---|---|---|
| 1 | gamma | 直接改客户端 gamma 选项 | `camera` + `persist` | 设定值经宿主校验，超出范围会被拒 |
| 2 | zoom | 改 FOV + 按键 | `camera` + `input` | 按键由宿主绑定表统一管理 |
| 3 | freecam_plus | 解耦相机、改输入 | `camera` + `input` | 相机状态归宿主，模组只能申请开关 |
| 4 | appleskin | 读玩家饥饿值画 HUD | `player_state` + `hud_draw` | 只读、单条文本，绘制节流 |
| 5 | lookat | 射线取块名 | `world_read` + `hud_draw` | 射线由宿主算，距离上限 6 格 |
| 6 | shulker_peek | 读物品 NBT 画预览 | `item_nbt` | 只拿"摘要"，原始 NBT 不出宿主 |
| 7 | inventory_profiles | 存/切背包布局 | `persist` + `player_state` | 存档走受限目录，单次 ≤ 256 B |
| 8 | jei | 扫配方表画 UI | `registry_read` | 只读列表，绘制在客户端 UI 层 |
| 9 | minihud | 自算结构边界 + 画线 | `world_read` + `world_render` | 边界来自宿主，线框批量提交 |
| 10 | schematic | 读投影文件 + 落方块 + 幽灵 | `world_read/write` + `world_render` | 落方块受 `SETTABLE` 白名单，幽灵走 render |
| 11 | veinminer | 钩破坏事件 + 连锁 | `world_read/write` | 扫描半径 ≤ 16、单次 ≤ 64 条、写方块走白名单 |
| 12 | player_bot | 客户端驱假人 + `/player` 子命令 | `entity_control` | 假人在宿主生成，模组只发任务描述 |
| 13 | bridgingmod | ~~在 `use_item` HEAD 改朝向~~ | ~~`aim`~~ | **本轮暂缓**：不迁不改。按用户要求先不碰，等 aim 服务真机验证后再开独立分支 |
| 14 | 基岩破坏器 | 内核 `WHITELIST` + `PENDING` 状态机 | `blocks.special` | **高危**：只申请特殊破坏，补活塞/断拉杆/写 air 全在服务里；仍不掉眼镜、不掉传送门方块 |
| 15 | EnderLink | 直接持 EOS SDK 与隧道 | `net` | **高危**：隧道/鉴权在宿主；EOS 二进制不进公开包 |

## 三条落地纪律

1. **不改 native 通道**：hmod 版与 native 版可同时存在，功能对不齐就退回 native；M4 才做关通道对照。
2. **能力只增不破**：新增服务方法不 bump `mod_abi`；改签名才 bump，并同步发新 SDK。
3. **每个模组的 hmod 版必须在 manifest 里只声明它真用到的那几项能力**——多声明一项就是多开一扇门。

## 当前状态（2026-12-08）

- 14 个包全部编译成 `wasm32-unknown-unknown` 并通过 `tools/check_wasm_abi.py`：导入只有 `hmod.host_call` / `hmod.host_cap`，导出 `horizon_mod_abi` / `mod_init` / `mod_tick` / `memory`（bridgingmod 未包含）。
- 宿主侧 `hmod-host` 6 个单元测试通过（授权、白名单、特殊破坏含末地传送门框架、频率限制、联机鉴权、错误分层）。
- **未完成**：这些 hmod 目前是"契约版"——接口面、能力声明、拒绝路径都通了，但玩法细节（渲染样式、UI 布局、具体扫描策略）还没逐条对齐 native；那属于 M2/M3 的活。
