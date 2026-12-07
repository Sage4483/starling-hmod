//! hmod-host —— 宿主侧"能力服务"
//!
//! 这一层是安全边界：wasm 模组唯一能碰到的东西。所有"危险动作"（写方块、破基岩/破框架、
//! 联机、准心重瞄）都在这里实现一次，并做白名单、范围、频率校验。
//!
//! 该 crate 是纯 std、无 wasm 依赖，方便在 CI 里直接跑单元测试；
//! 真正接进游戏时由 horizon-mod-wasm 的 `host_call` 导出转调 `Sandbox::dispatch`。

use std::collections::{BTreeMap, HashMap};

pub use hmod_abi::{m, svc, Refusal};

/// 能力名（与 manifest 的 `capabilities` 一一对应）
pub mod cap {
    pub const WORLD_READ: &str = "world_read";
    pub const WORLD_WRITE: &str = "world_write";
    pub const BLOCKS_SPECIAL: &str = "blocks.special";
    pub const NET: &str = "net";
    pub const AIM: &str = "aim";
    pub const HUD: &str = "hud_draw";
    pub const RENDER: &str = "world_render";
    pub const PERSIST: &str = "persist";
    pub const PLAYER: &str = "player_state";
    pub const ENTITY: &str = "entity_control";
    pub const CAMERA: &str = "camera";
    pub const INPUT: &str = "input";
    pub const REGISTRY: &str = "registry_read";
    pub const ITEM: &str = "item_nbt";
}

/// 可以被 `blocks.set` 写入的方块 ID（白名单）。基岩/框架这类"本不该被普通模组碰"的
/// 方块，只能走 `break_special`，不能走裸 set。
pub const SETTABLE: &[&str] = &[
    "minecraft:air",
    "minecraft:stone",
    "minecraft:dirt",
    "minecraft:glass",
    "minecraft:torch",
    "minecraft:lever",
    "minecraft:piston",
    "minecraft:sticky_piston",
];

/// `break_special` 允许的目标类型
pub const SPECIAL_KINDS: &[(u8, &str)] = &[
    (1, "minecraft:bedrock"),
    (2, "minecraft:reinforced_deepslate"),
    (3, "minecraft:end_portal_frame"),
];

pub struct Limits {
    /// 每个服务每 tick 允许的调用次数
    pub per_tick: u32,
    /// 单次请求最大字节
    pub max_req: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Limits {
            per_tick: 64,
            max_req: 256,
        }
    }
}

pub struct Sandbox {
    grants: Vec<&'static str>,
    limits: Limits,
    calls: HashMap<u32, u32>,
    world: BTreeMap<[i32; 3], u32>,
    persist: BTreeMap<String, Vec<u8>>,
    /// 破特殊方块的待处理队列（服务侧状态机，模组看不到细节）
    pending: BTreeMap<[i32; 3], u8>,
    aim_token: u32,
    net_room: Option<String>,
}

impl Sandbox {
    pub fn new(grants: Vec<&'static str>) -> Self {
        Sandbox {
            grants,
            limits: Limits::default(),
            calls: HashMap::new(),
            world: BTreeMap::new(),
            persist: BTreeMap::new(),
            pending: BTreeMap::new(),
            aim_token: 0,
            net_room: None,
        }
    }

    pub fn granted(&self, c: &str) -> bool {
        self.grants.iter().any(|g| *g == c)
    }

    /// 每个游戏 tick 调一次，重置频率计数
    pub fn tick(&mut self) {
        self.calls.clear();
    }

    fn charge(&mut self, service: u32) -> Result<(), Refusal> {
        let e = self.calls.entry(service).or_insert(0);
        if *e >= self.limits.per_tick {
            return Err(Refusal::RateLimited);
        }
        *e += 1;
        Ok(())
    }

    fn need(&self, c: &str) -> Result<(), Refusal> {
        if self.granted(c) {
            Ok(())
        } else {
            Err(Refusal::NotGranted)
        }
    }

    pub fn dispatch(&mut self, service: u32, method: u32, req: &[u8]) -> Result<Vec<u8>, Refusal> {
        if req.len() > self.limits.max_req as usize {
            return Err(Refusal::BadArgs);
        }
        self.charge(service)?;
        let mut r = hmod_abi::R::new(req);
        match (service, method) {
            (svc::BLOCKS, m::GET) => {
                self.need(cap::WORLD_READ)?;
                let p = pos(&mut r);
                let v = self.world.get(&p).copied();
                let mut out = Vec::new();
                out.push(v.is_some() as u8);
                if let Some(v) = v {
                    out.extend_from_slice(&v.to_le_bytes());
                }
                Ok(out)
            }
            (svc::BLOCKS, m::SET) => {
                self.need(cap::WORLD_WRITE)?;
                let p = pos(&mut r);
                let id = r.u32();
                if !SETTABLE.iter().any(|n| state_id(*n) == id) {
                    return Err(Refusal::BadArgs);
                }
                bounds(p)?;
                self.world.insert(p, id);
                Ok(vec![1])
            }
            (svc::BLOCKS, m::BREAK_SPECIAL) => {
                self.need(cap::BLOCKS_SPECIAL)?;
                let p = pos(&mut r);
                let kind = r.u8();
                if !SPECIAL_KINDS.iter().any(|(k, _)| *k == kind) {
                    return Err(Refusal::BadArgs);
                }
                bounds(p)?;
                // 服务侧状态机：只登记"这一格有人请求特殊破坏"，真正补活塞/断拉杆由宿主的
                // tick 驱动执行（native 侧的 bedrock_miner_extra 逻辑迁到这里）。
                self.pending.insert(p, kind);
                Ok(vec![1])
            }
            (svc::BLOCKS, m::SCAN) => {
                self.need(cap::WORLD_READ)?;
                let p = pos(&mut r);
                let radius = r.u32().min(16);
                let mut out = Vec::new();
                let mut n = 0u32;
                for dx in -(radius as i32)..=radius as i32 {
                    for dy in -(radius as i32)..=radius as i32 {
                        for dz in -(radius as i32)..=radius as i32 {
                            let q = [p[0] + dx, p[1] + dy, p[2] + dz];
                            if let Some(s) = self.world.get(&q) {
                                n += 1;
                                out.extend_from_slice(&q[0].to_le_bytes());
                                out.extend_from_slice(&q[1].to_le_bytes());
                                out.extend_from_slice(&q[2].to_le_bytes());
                                out.extend_from_slice(&s.to_le_bytes());
                                if n >= 64 {
                                    break;
                                }
                            }
                        }
                    }
                }
                Ok(out)
            }
            (svc::NET, m::JOIN) => {
                self.need(cap::NET)?;
                let code = r.str();
                if code.is_empty() {
                    return Err(Refusal::BadArgs);
                }
                self.net_room = Some(code.to_string());
                Ok(vec![1])
            }
            (svc::NET, m::LEAVE) => {
                self.need(cap::NET)?;
                self.net_room = None;
                Ok(vec![1])
            }
            (svc::NET, m::STATE) => {
                self.need(cap::NET)?;
                let mut out = Vec::new();
                out.push(self.net_room.is_some() as u8);
                if let Some(room) = &self.net_room {
                    let b = room.as_bytes();
                    out.extend_from_slice(&(b.len() as u32).to_le_bytes());
                    out.extend_from_slice(b);
                }
                Ok(out)
            }
            (svc::AIM, m::REQUEST) => {
                self.need(cap::AIM)?;
                let reach = r.f32();
                let step = r.f32();
                if !(0.0..=6.0).contains(&reach) || !(0.0..=90.0).contains(&step) {
                    return Err(Refusal::BadArgs);
                }
                self.aim_token = self.aim_token.wrapping_add(1);
                let mut out = Vec::new();
                out.extend_from_slice(&self.aim_token.to_le_bytes());
                Ok(out)
            }
            (svc::AIM, m::RELEASE) => {
                self.need(cap::AIM)?;
                self.aim_token = 0;
                Ok(vec![1])
            }
            (svc::HUD, m::TEXT) => {
                self.need(cap::HUD)?;
                let _x = r.u32() as i32;
                let _y = r.u32() as i32;
                let _t = r.str();
                Ok(vec![1])
            }
            (svc::HUD, m::LINE) => {
                self.need(cap::HUD)?;
                Ok(vec![1])
            }
            (svc::RENDER, m::BOX) => {
                self.need(cap::RENDER)?;
                Ok(vec![1])
            }
            (svc::PERSIST, m::WRITE) => {
                self.need(cap::PERSIST)?;
                let k = r.str().to_string();
                let n = r.u32() as usize;
                if k.is_empty() || n > 256 {
                    return Err(Refusal::BadArgs);
                }
                let mut buf = Vec::with_capacity(n);
                for _ in 0..n {
                    buf.push(r.u8());
                }
                self.persist.insert(k, buf);
                Ok(vec![1])
            }
            (svc::PERSIST, m::READ) => {
                self.need(cap::PERSIST)?;
                let k = r.str().to_string();
                let v = self.persist.get(&k).cloned().unwrap_or_default();
                let mut out = Vec::new();
                out.extend_from_slice(&(v.len() as u32).to_le_bytes());
                out.extend_from_slice(&v);
                Ok(out)
            }
            (svc::CAMERA, m::SET_GAMMA) | (svc::CAMERA, m::SET_FOV) | (svc::CAMERA, m::FREE_CAM) => {
                self.need(cap::CAMERA)?;
                Ok(vec![1])
            }
            (svc::INPUT, m::BIND) => {
                self.need(cap::INPUT)?;
                let _k = r.str();
                let _a = r.str();
                Ok(vec![1])
            }
            (svc::PLAYER, m::FOOD) => {
                self.need(cap::PLAYER)?;
                let mut out = Vec::new();
                out.extend_from_slice(&20u32.to_le_bytes());
                out.extend_from_slice(&5.0f32.to_bits().to_le_bytes());
                Ok(out)
            }
            (svc::PLAYER, m::LAYOUT_SAVE) => {
                self.need(cap::PERSIST)?;
                Ok(vec![1])
            }
            (svc::PLAYER, m::LAYOUT_LOAD) => {
                self.need(cap::PERSIST)?;
                Ok(vec![1])
            }
            (svc::ENTITY, m::SPAWN_BOT) => {
                self.need(cap::ENTITY)?;
                let _name = r.str();
                Ok(vec![1])
            }
            (svc::ENTITY, m::BOT_TASK) => {
                self.need(cap::ENTITY)?;
                let _task = r.str();
                Ok(vec![1])
            }
            (svc::REGISTRY, m::RECIPE_LIST) => {
                self.need(cap::REGISTRY)?;
                Ok(vec![1])
            }
            (svc::ITEM, m::NBT_SUMMARY) => {
                self.need(cap::ITEM)?;
                Ok(vec![1])
            }
            _ if !known_service(service) => Err(Refusal::UnknownService),
            _ => Err(Refusal::UnknownMethod),
        }
    }

    /// 宿主每 tick 的收尾：把"特殊破坏"请求真正落地（这里用 world 表模拟）
    pub fn drain_pending(&mut self) -> usize {
        let list: Vec<([i32; 3], u8)> = self.pending.iter().map(|(k, v)| (*k, *v)).collect();
        self.pending.clear();
        let mut n = 0;
        for (p, _k) in list {
            self.world.remove(&p);
            n += 1;
        }
        n
    }
}

fn pos(r: &mut hmod_abi::R<'_>) -> [i32; 3] {
    [r.i32(), r.i32(), r.i32()]
}

fn bounds(p: [i32; 3]) -> Result<(), Refusal> {
    if p[1] < -64 || p[1] > 320 {
        return Err(Refusal::OutOfBounds);
    }
    Ok(())
}

fn known_service(s: u32) -> bool {
    (svc::BLOCKS..=svc::ITEM).contains(&s)
}

/// 方块名 -> 稳定的数字 ID（真实实现里查 host registry；这里用固定哈希，方便测试）
pub fn state_id(name: &str) -> u32 {
    let mut h: u32 = 0x811c_9dc5;
    for b in name.as_bytes() {
        h ^= *b as u32;
        h = h.wrapping_mul(0x0100_0193);
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req_set(p: [i32; 3], id: u32) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&(p[0] as u32).to_le_bytes());
        out.extend_from_slice(&(p[1] as u32).to_le_bytes());
        out.extend_from_slice(&(p[2] as u32).to_le_bytes());
        out.extend_from_slice(&id.to_le_bytes());
        out
    }

    #[test]
    fn 未授权能力被拒绝() {
        let mut s = Sandbox::new(vec![]);
        let err = s
            .dispatch(svc::BLOCKS, m::SET, &req_set([0, 64, 0], state_id("minecraft:stone")))
            .unwrap_err();
        assert_eq!(err, Refusal::NotGranted);
    }

    #[test]
    fn 白名单外的方块写不进去() {
        let mut s = Sandbox::new(vec![cap::WORLD_WRITE]);
        let err = s
            .dispatch(
                svc::BLOCKS,
                m::SET,
                &req_set([0, 64, 0], state_id("minecraft:bedrock")),
            )
            .unwrap_err();
        assert_eq!(err, Refusal::BadArgs, "基岩必须走 break_special，不能裸 set");
    }

    #[test]
    fn 特殊破坏覆盖基岩与末地传送门框架() {
        let mut s = Sandbox::new(vec![cap::BLOCKS_SPECIAL]);
        s.world.insert([0, 64, 0], state_id("minecraft:bedrock"));
        s.world
            .insert([1, 64, 0], state_id("minecraft:end_portal_frame"));
        let mut req = Vec::new();
        req.extend_from_slice(&0u32.to_le_bytes());
        req.extend_from_slice(&64u32.to_le_bytes());
        req.extend_from_slice(&0u32.to_le_bytes());
        req.push(1);
        assert_eq!(s.dispatch(svc::BLOCKS, m::BREAK_SPECIAL, &req).unwrap(), vec![1]);
        let mut req2 = Vec::new();
        req2.extend_from_slice(&1u32.to_le_bytes());
        req2.extend_from_slice(&64u32.to_le_bytes());
        req2.extend_from_slice(&0u32.to_le_bytes());
        req2.push(3);
        assert_eq!(s.dispatch(svc::BLOCKS, m::BREAK_SPECIAL, &req2).unwrap(), vec![1]);
        assert_eq!(s.drain_pending(), 2);
        assert!(s.world.is_empty());
    }

    #[test]
    fn 连接频次被限制() {
        let mut s = Sandbox::new(vec![cap::WORLD_READ]);
        for _ in 0..64 {
            s.dispatch(svc::BLOCKS, m::GET, &vec![0u8; 12]).unwrap();
        }
        assert_eq!(
            s.dispatch(svc::BLOCKS, m::GET, &vec![0u8; 12]).unwrap_err(),
            Refusal::RateLimited
        );
        s.tick();
        assert!(s.dispatch(svc::BLOCKS, m::GET, &vec![0u8; 12]).is_ok());
    }

    #[test]
    fn 联机服务先鉴权再进房() {
        let mut s = Sandbox::new(vec![cap::NET]);
        let mut req = Vec::new();
        req.push(6u8);
        req.extend_from_slice(b"ABC123");
        s.dispatch(svc::NET, m::JOIN, &req).unwrap();
        let st = s.dispatch(svc::NET, m::STATE, &[]).unwrap();
        assert_eq!(st[0], 1);
    }

    #[test]
    fn 未知服务与方法分开报错() {
        let mut s = Sandbox::new(vec![]);
        assert_eq!(
            s.dispatch(99, 1, &[]).unwrap_err(),
            Refusal::UnknownService
        );
        assert_eq!(
            s.dispatch(svc::BLOCKS, 88, &[]).unwrap_err(),
            Refusal::UnknownMethod
        );
    }
}
