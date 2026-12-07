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

/// 原 native 行为：扫配方注册表并在 UI 里画格子。
/// 沙箱版：只拿"配方条目摘要"，绘制在客户端 UI 里做（宿主给的是只读列表）。
#[no_mangle]
pub extern "C" fn mod_init() -> u32 {
    let mut c = api::Call::default();
    match c.invoke(svc::REGISTRY, m::RECIPE_LIST, |w| {
        w.u32(0);
    }) {
        Ok(_) => 0,
        Err(r) => denied(r),
    }
}

#[no_mangle]
pub extern "C" fn mod_tick(_ms: u32) -> u32 {
    0
}
