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

/// 高危能力：原 native 直接持有 EOS SDK 与隧道。沙箱版只能请求 join，
/// 隧道、鉴权、EOS 全留在宿主，EOS 二进制不进公开包（见 NOTICE.md）。
#[no_mangle]
pub extern "C" fn mod_init() -> u32 {
    match api::net_join("") {
        Ok(()) => 0,
        Err(Refusal::BadArgs) => 2003, // 房间号还没输，正常状态
        Err(r) => denied(r),
    }
}

#[no_mangle]
pub extern "C" fn mod_tick(_ms: u32) -> u32 {
    0
}
