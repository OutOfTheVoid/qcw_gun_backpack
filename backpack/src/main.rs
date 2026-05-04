#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32g4::stm32g474 as pac;

mod init;
mod debug_led;
mod psfb;
mod qcw_buck;
mod voltage_monitor;

use init::*;

use tc_com::{TcCom, Message};
use time;

const KEEPALIVE_MAX_US: u64 = 2000;

#[entry]
unsafe fn main() -> ! {
    //let cpac = pac::CorePeripherals::steal();
    let pac = pac::Peripherals::steal();

    system_init(&pac);
    time::init(&pac);
    debug_led::setup(&pac);
    debug_led::set(&pac, false);
    voltage_monitor::init(&pac);
    psfb::init(&pac);
    qcw_buck::init(&pac);
    let mut com = TcCom::new(&pac);

    'startup: loop {
        if let Some(message) = com.check(&pac) {
            match message {
                Message::Startup => break 'startup,
                _ => error_blink(&pac)
            }
        }
    }

    let mut t_last_keepalive = time::time_us(&pac);

    loop {
        let t_now = time::time_us(&pac);
        let dt_keepalive = t_now - t_last_keepalive;

        if dt_keepalive > KEEPALIVE_MAX_US {
            error_blink(&pac);
        }

        if let Some(message) = com.check(&pac) {
            match message {
                Message::KeepAlive => {
                    t_last_keepalive = t_now;
                },
                _ => error_blink(&pac),
            }
        }
    }
}

fn error_blink(pac: &pac::Peripherals) -> ! {
    psfb::set_duty(pac, 0);
    qcw_buck::set_duty(pac, 0);

    let mut state = false;
    loop {
        debug_led::set(pac, state);
        state = !state;
        time::delay_us(pac, 50_000);
    }
}
