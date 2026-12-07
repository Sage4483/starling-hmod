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

/// 原 native 行为：读物品 NBT 里的 BlockEntityTag，画一个假容器。
/// 沙箱版：只请求"摘要"，容器内容由宿主返回，模组拿不到原始 NBT。
#[no_mangle]
pub extern "C" fn mod_init() -> u32 {
    0
}

#[no_mangle]
pub extern "C" fn mod_tick(_ms: u32) -> u32 {
    let mut c = api::Call::default();
    match c.invoke(svc::ITEM, m::CONTAINER_PREVIEW, |w| {
        w.u8(0);
    }) {
        Ok(_) => 0,
        Err(r) => denied(r),
    }
}
