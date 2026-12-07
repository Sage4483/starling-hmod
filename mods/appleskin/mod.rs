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
    0
}

/// 每帧只发一条文本；数值由 player 服务给，模组不做世界读取。
#[no_mangle]
pub extern "C" fn mod_tick(_ms: u32) -> u32 {
    match api::player_food() {
        Ok((food, sat)) => {
            let mut buf = [0u8; 24];
            let text = fmt_food(&mut buf, food, sat);
            match api::hud_text(10, 10, text) {
                Ok(()) => 0,
                Err(r) => denied(r),
            }
        }
        Err(r) => denied(r),
    }
}

fn fmt_food(buf: &mut [u8; 24], food: u32, sat: f32) -> &str {
    let a = food.min(20);
    let mut n = 0;
    buf[n] = b'F';
    n += 1;
    buf[n] = b':';
    n += 1;
    if a < 10 {
        buf[n] = b'0' + a as u8;
        n += 1;
    } else {
        buf[n] = b'1';
        n += 1;
        buf[n] = b'0';
        n += 1;
    }
    buf[n] = b' ';
    n += 1;
    buf[n] = b'S';
    n += 1;
    buf[n] = b':';
    n += 1;
    let s = (sat * 10.0) as u32 % 100;
    buf[n] = b'0' + (s / 10) as u8;
    n += 1;
    buf[n] = b'0' + (s % 10) as u8;
    n += 1;
    core::str::from_utf8(&buf[..n]).unwrap_or("F:--")
}
