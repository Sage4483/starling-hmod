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

/// 高危能力：原 native 在内核里维护 `WHITELIST` + `PENDING` 状态机（bedrock_miner_extra.rs）。
/// 沙箱版：模组只"申请"特殊破坏，补活塞/断拉杆/写 air 全在 blocks 服务里做。
/// kind: 1 基岩 / 2 加固深板岩 / 3 末地传送门框架
const TARGETS: [(u8, &str); 3] = [
    (1, "minecraft:bedrock"),
    (2, "minecraft:reinforced_deepslate"),
    (3, "minecraft:end_portal_frame"),
];

#[no_mangle]
pub extern "C" fn mod_init() -> u32 {
    0
}

#[no_mangle]
pub extern "C" fn mod_tick(_ms: u32) -> u32 {
    let mut i = 0;
    while i < TARGETS.len() {
        let (kind, _name) = TARGETS[i];
        match api::blocks_break_special([0, 64, 0], kind) {
            Ok(_) => {}
            Err(r) => return 1000 + r as u32,
        }
        i += 1;
    }
    0
}
