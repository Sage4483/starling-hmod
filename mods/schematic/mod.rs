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

/// 投影的"幽灵方块"由 render 服务画，真正落方块走 blocks.set（服务侧白名单 + 越界校验）。
#[no_mangle]
pub extern "C" fn mod_init() -> u32 {
    0
}

#[no_mangle]
pub extern "C" fn mod_tick(_ms: u32) -> u32 {
    let origin = [0, 64, 0];
    let mut c = api::Call::default();
    match c.invoke(svc::RENDER, m::GHOST_BLOCK, |w| {
        w.u32(origin[0] as u32)
            .u32(origin[1] as u32)
            .u32(origin[2] as u32)
            .u32(0x80ff_ffff);
    }) {
        Ok(_) => {}
        Err(r) => return denied(r),
    }
    match api::blocks_get(origin) {
        Ok(Some(_)) => 0,
        Ok(None) => 0,
        Err(r) => denied(r),
    }
}
