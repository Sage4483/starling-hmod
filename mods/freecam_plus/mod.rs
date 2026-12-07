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

#[no_mangle]
pub extern "C" fn mod_init() -> u32 {
    let mut c = api::Call::default();
    match c.invoke(svc::CAMERA, m::FREE_CAM, |w| {
        w.u8(1);
    }) {
        Ok(_) => {
            let _ = api::input_bind("KEY_F6", "freecam.toggle");
            0
        }
        Err(r) => denied(r),
    }
}

#[no_mangle]
pub extern "C" fn mod_tick(_ms: u32) -> u32 {
    0
}
