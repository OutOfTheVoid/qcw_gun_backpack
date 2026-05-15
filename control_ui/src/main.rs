#![no_std]
#![no_main]

use alloc::format;
use cortex_m_rt::entry;
use panic_halt as _;
use stm32g4::stm32g474::{self as pac, Peripherals};

mod init;
mod debug_led;
mod vfd;
mod control_panel;

use init::*;
use embedded_alloc::LlffHeap;

use crate::vfd::Framebuffer;

extern crate alloc;

#[global_allocator]
static HEAP: LlffHeap = LlffHeap::empty();

#[entry]
unsafe fn main() -> ! {
    let pac = pac::Peripherals::steal();
    system_init(&pac);

    unsafe {
        embedded_alloc::init!(HEAP, 2048);
    }

    debug_led::setup(&pac);
    debug_led::set(&pac, false);
    time::init(&pac);
    vfd::init(&pac, 160_000_000);

    time::delay_us(&pac, 500_000);

    let mut control_panel = control_panel::ControlPanel::init(&pac);

    loop {
        if let Err(e) = control_panel.update(&pac) {
            report_error(pac, e);
        }
    }
}

fn report_error(pac: Peripherals, message: &str) -> ! {
    let mut fb = vfd::Framebuffer::new();
    fb.write_string(0, 0, &format!("ERROR: {}", message));
    vfd::present(&pac, &fb);
    loop {}
}
