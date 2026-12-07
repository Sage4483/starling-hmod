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

/// 原 native 行为：自己算结构边界、自己画线。
/// 沙箱版：边界来自 world 服务，绘制走 render 服务（批量、节流）。
#[no_mangle]
pub extern "C" fn mod_init() -> u32 {
    0
}

#[no_mangle]
pub extern "C" fn mod_tick(_ms: u32) -> u32 {
    let mut c = api::Call::default();
    let n = match c.invoke(svc::WORLD, m::STRUCTURE, |_| {}) {
        Ok(n) => n,
        Err(r) => return denied(r),
    };
    let mut r = c.read(n);
    if !r.bool() {
        return 0;
    }
    let a = [r.i32(), r.i32(), r.i32()];
    let b = [r.i32(), r.i32(), r.i32()];
    match api::render_box(a, b, 0x40ff_ffff) {
        Ok(()) => 0,
        Err(e) => denied(e),
    }
}
