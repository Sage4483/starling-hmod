# 能力矩阵（初稿，M0 逐条核对后再定稿）

能力枚举：`world_read` `world_write` `block_break` `item_nbt` `player_state` `hud_draw`
`world_render` `camera` `input` `persist` `net` `registry_read` `entity_control` `recipe_read`

| 模组 | 需要的能力 | 归属 | 迁移档 |
|---|---|---|---|
| gamma | `client_render`、设置持久化 | 普通 hook | 好迁 |
| zoom | `camera`（FOV 覆盖）、`input`（按键） | 普通 hook | 好迁 |
| freecam_plus | `camera`（解耦视角）、`input` | 普通 hook（相机接口要确认覆盖度） | 中 |
| appleskin | `player_state`、`hud_draw` | 普通 hook | 好迁 |
| lookat | `world_read`（射线取块/实体）、`hud_draw` | 普通 hook | 好迁 |
| shulker_peek | `item_nbt`、client UI 提示 | 普通 hook | 好迁 |
| inventory_profiles | `persist`、背包布局读写 | 普通 hook | 好迁 |
| jei | `recipe_read`、client UI 绘制 | 普通 hook + 渲染节流 | 中 |
| minihud | `world_read`、`world_render`（线框）、结构数据 | 普通 hook + `render.batch` 服务 | 中 |
| schematic | `world_read/write`、`world_render`、投影文件读 | 普通 hook + 渲染/文件服务 | 中 |
| veinminer | `block_break` 事件、`world_read`、连锁请求 | 普通 hook | 好迁 |
| player_bot | `entity_control`、`world_read/write`、寻路 | 服务化（假人 AI 在宿主） | 中 |
| bridgingmod | `aim`（准心探边重瞄，必须在 `use_item` HEAD） | **服务 `aim`** | 高危→服务（**本轮暂缓，不动**） |
| 基岩破坏器 | `blocks.request_break_special`（活塞+拉杆状态机） | **服务 `blocks`** | 高危→服务 |
| EnderLink | `net`（隧道、房间号、EOS） | **服务 `net`**（EOS 留在宿主，不进公开包） | 高危→服务 |

## 待核问题（M0 必须回答）

1. `camera` 在 wasm 侧是否可写？只读还是可覆盖 FOV / 位置？
2. `hud_draw` / `world_render` 的批量接口是否已存在，还是需要新增？
3. `persist` 是否走 cap-std 受限目录、有无大小上限？
4. `block_break` 事件在 wasm 侧有没有 after 阶段（veinminer 需要"破坏后连锁"）？
5. 服务侧改写方块是否受"服务端权威"限制（多人房里客户端能不能请求）？
