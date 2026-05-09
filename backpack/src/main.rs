#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32g4::stm32g474 as pac;
use pac::Peripherals;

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
    rgb::init(&pac);
    rgb::set_color(&pac, rgb::COLOR_STARTUP);

    time::init(&pac);
    debug_led::setup(&pac);
    debug_led::set(&pac, false);
    //voltage_monitor::init(&pac);
    psfb::init(&pac);
    qcw_buck::init(&pac);

    let mut com = TcCom::new(&pac, 160_000_000);

    // wait 1s before handshake
    time::delay_us(&pac, 1_000_000);
    rgb::set_color(&pac, rgb::COLOR_HANDSHAKE);

    'startup: loop {
        if let Some(message) = com.check(&pac) {
            match message {
                Message::Startup => {
                    rgb::set_color(&pac, rgb::COLOR_IDLE);
                    break 'startup;
                },
                _ => fatal_error(&pac)
            }
        }
    }

    let mut t_last_keepalive = time::time_us(&pac);

    loop {
        let t_now = time::time_us(&pac);
        let dt_keepalive = t_now - t_last_keepalive;

        if dt_keepalive > KEEPALIVE_MAX_US {
            fatal_error(&pac);
        }

        if let Some(message) = com.check(&pac) {
            match message {
                Message::KeepAlive => {
                    com.send(&pac, Message::KeepAlive);
                    t_last_keepalive = t_now;
                },
                _ => fatal_error(&pac),
            }
        }
    }
}

fn fatal_error(pac: &pac::Peripherals) -> ! {
    psfb::set_duty(pac, 0);
    qcw_buck::set_duty(pac, 0);
    rgb::set_color(&pac, rgb::COLOR_ERROR);
    loop {
        rgb::set_color(pac, rgb::COLOR_ERROR);
        time::delay_us(pac, 1_000_000);
        rgb::set_color(pac, rgb::COLOR_OFF);
        time::delay_us(pac, 1_000_000);
    }
}

fn low_battery(pac: &Peripherals) -> ! {
    psfb::set_duty(pac, 0);
    qcw_buck::set_duty(pac, 0);
    loop {
        rgb::set_color(pac, rgb::COLOR_LOW_BATTERY_A);
        time::delay_us(pac, 300_000);
        rgb::set_color(pac, rgb::COLOR_LOW_BATTERY_B);
        time::delay_us(pac, 300_000);
    }
}
