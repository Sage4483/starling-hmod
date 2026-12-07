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

/// 原 native 行为：射线取目标方块，直接把名字打到 HUD。
#[no_mangle]
pub extern "C" fn mod_init() -> u32 {
    0
}

#[no_mangle]
pub extern "C" fn mod_tick(_ms: u32) -> u32 {
    let mut c = api::Call::default();
    let n = match c.invoke(svc::WORLD, m::RAYCAST, |w| {
        w.f32(5.0);
    }) {
        Ok(n) => n,
        Err(r) => return denied(r),
    };
    let mut r = c.read(n);
    let hit = r.bool();
    if !hit {
        return 0;
    }
    let x = r.i32();
    let y = r.i32();
    let z = r.i32();
    let mut buf = [0u8; 16];
    let text = fmt_pos(&mut buf, x, y, z);
    match api::hud_text(10, 30, text) {
        Ok(()) => 0,
        Err(e) => denied(e),
    }
}

fn fmt_pos(buf: &mut [u8; 16], x: i32, y: i32, z: i32) -> &str {
    let mut n = 0usize;
    for v in [x, y, z] {
        let neg = v < 0;
        let mut a = v.unsigned_abs();
        if neg {
            buf[n] = b'-';
            n += 1;
        }
        let mut digits = [0u8; 6];
        let mut d = 0;
        loop {
            digits[d] = b'0' + (a % 10) as u8;
            a /= 10;
            d += 1;
            if a == 0 {
                break;
            }
        }
        while d > 0 {
            d -= 1;
            buf[n] = digits[d];
            n += 1;
        }
        buf[n] = b' ';
        n += 1;
    }
    core::str::from_utf8(&buf[..n]).unwrap_or("?")
}
