#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32g4::stm32g474 as pac;

mod init;
mod time;
mod debug_led;
mod psfb;
mod qcw_buck;
mod usart;

use init::*;

#[entry]
unsafe fn main() -> ! {
    //let cpac = pac::CorePeripherals::steal();
    let pac = pac::Peripherals::steal();

    system_init(&pac);
    time::init(&pac);
    debug_led::setup(&pac);
    debug_led::set(&pac, false);
    //psfb::init(&pac);
    //psfb::set_duty(&pac, 0x0100);
    qcw_buck::init(&pac);
    qcw_buck::set_duty(&pac, 0x8000);

    const RAMP_TIME_US: u32 = 10_000;
    const OFF_TIME_US: u32 = 490_000;

    //let mut blink = true;
    loop {
        for t in 0..10_000 {
            qcw_buck::set_duty(&pac, ((t as u32 * 0xFFFF) / RAMP_TIME_US) as u16);
            time::delay_us(&pac, 1);
        }
        qcw_buck::set_duty(&pac, 0);
        time::delay_us(&pac, OFF_TIME_US as u64);
    }
}
