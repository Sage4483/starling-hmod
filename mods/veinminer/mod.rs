#![no_std]
#![allow(clippy::missing_safety_doc)]

use hmod_abi::{api, m, svc, Refusal};
#[allow(unused_imports)]
use hmod_abi::{m as _m, svc as _svc};

hmod_abi::export_abi!();

#[panic_handler]
fn on_panic(_: &core::panic::PanicInfo) -> ! {
    loop {}
}

fn denied(r: Refusal) -> u32 {
    1000 + r as u32
}

/// 原 native 行为：钩 BlockBreak 事件后广度搜索同类方块并逐个破坏。
/// 沙箱版：搜索走 blocks.scan（宿主限制半径/条数），破坏走被白名单约束的 blocks.set。
#[no_mangle]
pub extern "C" fn mod_init() -> u32 {
    0
}

#[no_mangle]
pub extern "C" fn mod_tick(_ms: u32) -> u32 {
    let center = [0, 64, 0];
    let mut c = api::Call::default();
    let n = match c.invoke(svc::BLOCKS, m::SCAN, |w| {
        w.u32(center[0] as u32)
            .u32(center[1] as u32)
            .u32(center[2] as u32)
            .u32(4);
    }) {
        Ok(n) => n,
        Err(r) => return denied(r),
    };
    let rec = n / 16;
    if rec == 0 {
        return 0;
    }
    let mut r = c.read(n);
    for _ in 0..rec.min(16) {
        let p = [r.i32(), r.i32(), r.i32()];
        let _state = r.u32();
        let air = hmod_host_state_id_air();
        match api::blocks_set(p, air) {
            Ok(()) => {}
            Err(e) => return denied(e),
        }
    }
    0
}

/// air 的稳定 ID 与宿主 `state_id("minecraft:air")` 一致（FNV-1a 32）
fn hmod_host_state_id_air() -> u32 {
    let name = b"minecraft:air";
    let mut h: u32 = 0x811c_9dc5;
    let mut i = 0;
    while i < name.len() {
        h ^= name[i] as u32;
        h = h.wrapping_mul(0x0100_0193);
        i += 1;
    }
    h
}
