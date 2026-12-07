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

/// 原 native 行为：在客户端侧驱动假人实体、执行 /player 子命令。
/// 沙箱版：假人在宿主里生成，模组只能发"任务描述"，碰不到实体指针。
#[no_mangle]
pub extern "C" fn mod_init() -> u32 {
    let mut c = api::Call::default();
    match c.invoke(svc::ENTITY, m::SPAWN_BOT, |w| {
        w.str("bot_1");
    }) {
        Ok(_) => 0,
        Err(r) => denied(r),
    }
}

#[no_mangle]
pub extern "C" fn mod_tick(_ms: u32) -> u32 {
    let mut c = api::Call::default();
    match c.invoke(svc::ENTITY, m::BOT_TASK, |w| {
        w.str("idle");
    }) {
        Ok(_) => 0,
        Err(r) => denied(r),
    }
}
