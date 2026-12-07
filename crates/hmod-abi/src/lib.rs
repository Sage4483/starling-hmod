//! hmod-abi —— 沙箱里唯一的一扇门
//!
//! 设计要点：
//! 1. 模组只能通过 `host_call(service, method, req, out)` 发请求，没有任何"直接改世界"的符号；
//! 2. 能力（capability）在加载时由宿主按 manifest 授予，调用未授权能力返回 `Refusal::NotGranted`；
//! 3. 编码是手写的定长小端字节，不引入 serde，避免把序列化库带进沙箱；
//! 4. `mod_abi` 只在破坏签名时 +1；新增 service/method 属于增量。

#![no_std]
#![allow(clippy::missing_safety_doc)]

pub const MOD_ABI: u32 = 1;

// ---------- 宿主导入 ----------
// 换加载器只动这一处：import 模块名。入口签名与负载编码不变，模组代码一个字都不用改。
#[cfg(all(target_arch = "wasm32", not(feature = "sunrise")))]
mod imp {
    #[link(wasm_import_module = "hmod")]
    extern "C" {
        pub fn host_call(
            service: u32,
            method: u32,
            req: *const u8,
            req_len: u32,
            out: *mut u8,
            out_cap: u32,
        ) -> i64;
        pub fn host_cap(name: *const u8, name_len: u32) -> u32;
    }
}

#[cfg(all(target_arch = "wasm32", feature = "sunrise"))]
mod imp {
    #[link(wasm_import_module = "sunrise_host")]
    extern "C" {
        pub fn host_call(
            service: u32,
            method: u32,
            req: *const u8,
            req_len: u32,
            out: *mut u8,
            out_cap: u32,
        ) -> i64;
        pub fn host_cap(name: *const u8, name_len: u32) -> u32;
    }
}

#[cfg(target_arch = "wasm32")]
pub fn call(service: u32, method: u32, req: &[u8], out: &mut [u8]) -> Result<usize, Refusal> {
    let r = unsafe {
        imp::host_call(
            service,
            method,
            req.as_ptr(),
            req.len() as u32,
            out.as_mut_ptr(),
            out.len() as u32,
        )
    };
    if r >= 0 {
        Ok(r as usize)
    } else {
        Err(Refusal::from_code(r))
    }
}

#[cfg(target_arch = "wasm32")]
pub fn has_cap(name: &str) -> bool {
    unsafe { imp::host_cap(name.as_ptr(), name.len() as u32) == 1 }
}

// 非 wasm 目标（单元测试 / 宿主内部）用桩实现，保证同一份代码能编两边。
#[cfg(not(target_arch = "wasm32"))]
pub fn call(_s: u32, _m: u32, _req: &[u8], _out: &mut [u8]) -> Result<usize, Refusal> {
    Err(Refusal::NotGranted)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn has_cap(_name: &str) -> bool {
    false
}

// ---------- 拒绝理由 ----------
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    NotGranted,
    UnknownService,
    UnknownMethod,
    BadArgs,
    RateLimited,
    OutOfBounds,
    Unsupported,
    Internal,
}

impl Refusal {
    pub fn from_code(c: i64) -> Self {
        match -c {
            1 => Refusal::NotGranted,
            2 => Refusal::UnknownService,
            3 => Refusal::UnknownMethod,
            4 => Refusal::BadArgs,
            5 => Refusal::RateLimited,
            6 => Refusal::OutOfBounds,
            7 => Refusal::Unsupported,
            _ => Refusal::Internal,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Refusal::NotGranted => "能力未授予",
            Refusal::UnknownService => "服务不存在",
            Refusal::UnknownMethod => "方法不存在",
            Refusal::BadArgs => "参数非法",
            Refusal::RateLimited => "调用超频",
            Refusal::OutOfBounds => "坐标越界",
            Refusal::Unsupported => "当前侧别不支持",
            Refusal::Internal => "宿主内部错误",
        }
    }
}

// ---------- 服务 ID ----------
pub mod svc {
    pub const BLOCKS: u32 = 1;
    pub const NET: u32 = 2;
    pub const AIM: u32 = 3;
    pub const HUD: u32 = 4;
    pub const RENDER: u32 = 5;
    pub const PERSIST: u32 = 6;
    pub const WORLD: u32 = 7;
    pub const PLAYER: u32 = 8;
    pub const ENTITY: u32 = 9;
    pub const CAMERA: u32 = 10;
    pub const INPUT: u32 = 11;
    pub const REGISTRY: u32 = 12;
    pub const ITEM: u32 = 13;
}

// ---------- 方法 ID ----------
pub mod m {
    // blocks
    pub const GET: u32 = 1;
    pub const SET: u32 = 2;
    pub const BREAK_SPECIAL: u32 = 3;
    pub const SCAN: u32 = 4;
    // net
    pub const JOIN: u32 = 1;
    pub const LEAVE: u32 = 2;
    pub const STATE: u32 = 3;
    // aim
    pub const REQUEST: u32 = 1;
    pub const RELEASE: u32 = 2;
    // hud
    pub const LINE: u32 = 1;
    pub const TEXT: u32 = 2;
    pub const CLEAR: u32 = 3;
    // render
    pub const BOX: u32 = 1;
    pub const GHOST_BLOCK: u32 = 2;
    pub const FLUSH: u32 = 3;
    // persist
    pub const READ: u32 = 1;
    pub const WRITE: u32 = 2;
    // world
    pub const HEIGHT: u32 = 1;
    pub const BIOME: u32 = 2;
    pub const STRUCTURE: u32 = 3;
    pub const RAYCAST: u32 = 4;
    // player
    pub const FOOD: u32 = 1;
    pub const INVENTORY: u32 = 2;
    pub const LAYOUT_SAVE: u32 = 3;
    pub const LAYOUT_LOAD: u32 = 4;
    // entity
    pub const SPAWN_BOT: u32 = 1;
    pub const BOT_TASK: u32 = 2;
    pub const BOT_LIST: u32 = 3;
    // camera
    pub const SET_GAMMA: u32 = 1;
    pub const SET_FOV: u32 = 2;
    pub const FREE_CAM: u32 = 3;
    // input
    pub const BIND: u32 = 1;
    pub const CONSUME_KEY: u32 = 2;
    // registry
    pub const RECIPE_LIST: u32 = 1;
    pub const BLOCK_STATE: u32 = 2;
    // item
    pub const NBT_SUMMARY: u32 = 1;
    pub const CONTAINER_PREVIEW: u32 = 2;
}

// ---------- 手写编码 ----------
pub struct W<'a> {
    buf: &'a mut [u8],
    n: usize,
}

impl<'a> W<'a> {
    pub fn new(buf: &'a mut [u8]) -> Self {
        W { buf, n: 0 }
    }
    pub fn u8(&mut self, v: u8) -> &mut Self {
        if self.n + 1 <= self.buf.len() {
            self.buf[self.n] = v;
            self.n += 1;
        }
        self
    }
    pub fn u32(&mut self, v: u32) -> &mut Self {
        self.bytes(&v.to_le_bytes())
    }
    pub fn f32(&mut self, v: f32) -> &mut Self {
        self.u32(v.to_bits())
    }
    pub fn str(&mut self, s: &str) -> &mut Self {
        let b = s.as_bytes();
        let n = core::cmp::min(b.len(), 255) as u8;
        self.u8(n);
        self.bytes(&b[..n as usize])
    }
    pub fn bytes(&mut self, b: &[u8]) -> &mut Self {
        for x in b {
            if self.n < self.buf.len() {
                self.buf[self.n] = *x;
                self.n += 1;
            }
        }
        self
    }
    pub fn len(&self) -> usize {
        self.n
    }
}

pub struct R<'a> {
    buf: &'a [u8],
    n: usize,
}

impl<'a> R<'a> {
    pub fn new(buf: &'a [u8]) -> Self {
        R { buf, n: 0 }
    }
    pub fn u8(&mut self) -> u8 {
        let v = self.buf.get(self.n).copied().unwrap_or(0);
        self.n += 1;
        v
    }
    pub fn u32(&mut self) -> u32 {
        let mut b = [0u8; 4];
        for i in 0..4 {
            b[i] = self.u8();
        }
        u32::from_le_bytes(b)
    }
    pub fn f32(&mut self) -> f32 {
        f32::from_bits(self.u32())
    }
    pub fn i32(&mut self) -> i32 {
        self.u32() as i32
    }
    pub fn bool(&mut self) -> bool {
        self.u8() != 0
    }
    pub fn str(&mut self) -> &'a str {
        let n = self.u8() as usize;
        let start = core::cmp::min(self.n, self.buf.len());
        let end = core::cmp::min(start + n, self.buf.len());
        self.n = start + n;
        core::str::from_utf8(&self.buf[start..end]).unwrap_or("")
    }
}

pub const MAX_REQ: usize = 256;
pub const MAX_OUT: usize = 1024;

/// 模组作者在自己的 lib.rs 里调一次，导出 ABI 指纹。
#[macro_export]
macro_rules! export_abi {
    () => {
        #[no_mangle]
        pub extern "C" fn horizon_mod_abi() -> u32 {
            $crate::MOD_ABI
        }
    };
}

// ---------- 类型化包装 ----------
pub mod api {
    use super::*;

    /// 一次调用的固定缓冲，避免模组自己 new Vec。
    pub struct Call {
        req: [u8; MAX_REQ],
        out: [u8; MAX_OUT],
    }

    impl Default for Call {
        fn default() -> Self {
            Call {
                req: [0u8; MAX_REQ],
                out: [0u8; MAX_OUT],
            }
        }
    }

    impl Call {
        pub fn invoke(&mut self, service: u32, method: u32, fill: impl FnOnce(&mut W)) -> Result<usize, Refusal> {
            let mut w = W::new(&mut self.req);
            fill(&mut w);
            let n = w.len();
            call(service, method, &self.req[..n], &mut self.out)
        }
        pub fn read(&self, n: usize) -> R<'_> {
            R::new(&self.out[..n])
        }
    }

    pub fn blocks_get(pos: [i32; 3]) -> Result<Option<u32>, Refusal> {
        let mut c = Call::default();
        let n = c.invoke(svc::BLOCKS, m::GET, |w| {
            w.u32(pos[0] as u32).u32(pos[1] as u32).u32(pos[2] as u32);
        })?;
        let mut r = c.read(n);
        Ok(if r.bool() { Some(r.u32()) } else { None })
    }

    pub fn blocks_set(pos: [i32; 3], state: u32) -> Result<(), Refusal> {
        let mut c = Call::default();
        c.invoke(svc::BLOCKS, m::SET, |w| {
            w.u32(pos[0] as u32)
                .u32(pos[1] as u32)
                .u32(pos[2] as u32)
                .u32(state);
        })
        .map(|_| ())
    }

    /// kind: 1 = 基岩, 2 = 加固深板岩, 3 = 末地传送门框架
    pub fn blocks_break_special(pos: [i32; 3], kind: u8) -> Result<bool, Refusal> {
        let mut c = Call::default();
        let n = c.invoke(svc::BLOCKS, m::BREAK_SPECIAL, |w| {
            w.u32(pos[0] as u32)
                .u32(pos[1] as u32)
                .u32(pos[2] as u32)
                .u8(kind);
        })?;
        let mut r = c.read(n);
        Ok(r.bool())
    }

    pub fn net_join(code: &str) -> Result<(), Refusal> {
        let mut c = Call::default();
        c.invoke(svc::NET, m::JOIN, |w| {
            w.str(code);
        })
        .map(|_| ())
    }

    pub fn aim_request(reach: f32, pitch_step: f32) -> Result<(), Refusal> {
        let mut c = Call::default();
        c.invoke(svc::AIM, m::REQUEST, |w| {
            w.f32(reach).f32(pitch_step);
        })
        .map(|_| ())
    }

    pub fn hud_text(x: i32, y: i32, text: &str) -> Result<(), Refusal> {
        let mut c = Call::default();
        c.invoke(svc::HUD, m::TEXT, |w| {
            w.u32(x as u32).u32(y as u32).str(text);
        })
        .map(|_| ())
    }

    pub fn hud_line(a: [i32; 3], b: [i32; 3], rgba: u32) -> Result<(), Refusal> {
        let mut c = Call::default();
        c.invoke(svc::HUD, m::LINE, |w| {
            w.u32(a[0] as u32)
                .u32(a[1] as u32)
                .u32(a[2] as u32)
                .u32(b[0] as u32)
                .u32(b[1] as u32)
                .u32(b[2] as u32)
                .u32(rgba);
        })
        .map(|_| ())
    }

    pub fn render_box(a: [i32; 3], b: [i32; 3], rgba: u32) -> Result<(), Refusal> {
        let mut c = Call::default();
        c.invoke(svc::RENDER, m::BOX, |w| {
            w.u32(a[0] as u32)
                .u32(a[1] as u32)
                .u32(a[2] as u32)
                .u32(b[0] as u32)
                .u32(b[1] as u32)
                .u32(b[2] as u32)
                .u32(rgba);
        })
        .map(|_| ())
    }

    pub fn camera_gamma(v: f32) -> Result<(), Refusal> {
        let mut c = Call::default();
        c.invoke(svc::CAMERA, m::SET_GAMMA, |w| {
            w.f32(v);
        })
        .map(|_| ())
    }

    pub fn camera_fov(v: f32) -> Result<(), Refusal> {
        let mut c = Call::default();
        c.invoke(svc::CAMERA, m::SET_FOV, |w| {
            w.f32(v);
        })
        .map(|_| ())
    }

    pub fn input_bind(key: &str, action: &str) -> Result<(), Refusal> {
        let mut c = Call::default();
        c.invoke(svc::INPUT, m::BIND, |w| {
            w.str(key).str(action);
        })
        .map(|_| ())
    }

    pub fn player_food() -> Result<(u32, f32), Refusal> {
        let mut c = Call::default();
        let n = c.invoke(svc::PLAYER, m::FOOD, |_| {})?;
        let mut r = c.read(n);
        Ok((r.u32(), r.f32()))
    }

    pub fn persist_write(key: &str, data: &[u8]) -> Result<(), Refusal> {
        let mut c = Call::default();
        c.invoke(svc::PERSIST, m::WRITE, |w| {
            w.str(key).u32(data.len() as u32).bytes(data);
        })
        .map(|_| ())
    }

    pub fn persist_read(key: &str, out: &mut [u8]) -> Result<usize, Refusal> {
        let mut c = Call::default();
        c.invoke(svc::PERSIST, m::READ, |w| {
            w.str(key);
        })?;
        let mut r = c.read(MAX_OUT);
        let n = r.u32() as usize;
        Ok(n.min(out.len()))
    }
}
