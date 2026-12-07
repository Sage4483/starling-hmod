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

/// 原 native 行为：直接改客户端的 gamma 选项。沙箱版：只能向 camera 服务"请求"设定值。
#[no_mangle]
pub extern "C" fn mod_init() -> u32 {
    if !hmod_abi::has_cap("camera") {
        return 1001;
    }
    match api::camera_gamma(4.0) {
        Ok(()) => {
            let _ = api::persist_write("gamma/value", b"4.0");
            0
        }
        Err(r) => denied(r),
    }
}

#[no_mangle]
pub extern "C" fn mod_tick(_ms: u32) -> u32 {
    0
}
