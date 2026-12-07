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

const LAYOUT: &[u8] = b"hotbar=1,2,3,4,5,6,7,8,9;main=default";

#[no_mangle]
pub extern "C" fn mod_init() -> u32 {
    match api::persist_write("inv/layout-default", LAYOUT) {
        Ok(()) => 0,
        Err(r) => denied(r),
    }
}

#[no_mangle]
pub extern "C" fn mod_tick(_ms: u32) -> u32 {
    0
}
