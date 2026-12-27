//! Patch 'dunne-ui' voor de X-Pro 1 (firmware 3.82): geen std, geen VFP, ARM-modus. Draait uit vrij RAM (SD-boot).
//! De stubs in hooks.s bewaren r0-r3, r12, lr en de vlaggen, roepen een functie hieronder aan en voeren daarna
//! de verplaatste instructie uit. Alle hooks doen niets zolang de gegevens niet goedgekeurd zijn (stand != ACTIEF).
#![no_std]
#![no_main]
core::arch::global_asm!(include_str!(concat!(env!("MOD_GEN_DIR"), "/hooks.s")), options(raw));
include!(concat!(env!("MOD_GEN_DIR"), "/patch.rs"));
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! { loop {} }
