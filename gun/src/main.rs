#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32g4::stm32g474 as pac;
use pac::Peripherals;

mod init;
mod interrupter;
mod trigger;

use init::*;

use tc_com::{TcCom, Message};

use crate::trigger::Trigger;

const KEEPALIVE_SEND_INTERVAL_US: u64 = 1000;
const KEEPALIVE_MAX_US: u64 = 2000;

#[entry]
unsafe fn main() -> ! {
    let pac = pac::Peripherals::steal();
    system_init(&pac);
    time::init(&pac);
    rgb::init(&pac);
    interrupter::init(&pac);
    let mut trigger = Trigger::new(&pac);
    //let mut com = TcCom::new(&pac, 10_000_000);

    rgb::set_color(&pac, rgb::COLOR_STARTUP);

    // wait 1s before handshake
    //time::delay_us(&pac, 1_000_000);

    // send startup message
    //com.send(&pac, Message::Startup);
    rgb::set_color(&pac, rgb::COLOR_HANDSHAKE);

    /*'startup: loop {
        if let Some(message) = com.check(&pac) {
            match message {
                Message::Startup => {
                    rgb::set_color(&pac, rgb::COLOR_IDLE);
                    break 'startup;
                },
                _ => fatal_error(&pac),
            }
        }
    }*/

    #[allow(unused)]
    let mut charge_voltage = 0;

    //let t_now = time::time_us(&pac);
    //let mut t_last_keepalive_send = t_now;
    //let mut t_last_keepalive_receive = t_now;

    loop {
        /*let t_now = time::time_us(&pac);

        let dt_keepalive_send = t_now - t_last_keepalive_send;
        if dt_keepalive_send >= KEEPALIVE_SEND_INTERVAL_US {
            t_last_keepalive_send = t_now;
            com.send(&pac, Message::KeepAlive);
        }

        let dt_keepalive_receive = t_now - t_last_keepalive_receive;
        if dt_keepalive_receive > KEEPALIVE_MAX_US {
            fatal_error(&pac);
        }

        while let Some(message) = com.check(&pac) {
            match message {
                Message::KeepAlive => {
                    t_last_keepalive_receive = t_now;
                },
                Message::Error => {
                    fatal_error(&pac);
                },
                Message::LowBattery => {
                    low_battery(&pac);
                },
                Message::ReportChargeVoltage(voltage) => {
                    charge_voltage = voltage;
                },
                _ => {}
            }
        }*/

        if trigger.check(&pac) {
            interrupter::start(&pac, 20_000);
        }
        
    }
}

fn fatal_error(pac: &Peripherals) -> ! {
    loop {
        rgb::set_color(pac, rgb::COLOR_ERROR);
        time::delay_us(pac, 300_000);
        rgb::set_color(pac, rgb::COLOR_OFF);
        time::delay_us(pac, 300_000);
    }
}

fn low_battery(pac: &Peripherals) -> ! {
    loop {
        rgb::set_color(pac, rgb::COLOR_LOW_BATTERY_A);
        time::delay_us(pac, 300_000);
        rgb::set_color(pac, rgb::COLOR_LOW_BATTERY_B);
        time::delay_us(pac, 300_000);
    }
}
