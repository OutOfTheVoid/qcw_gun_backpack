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

use tc_com::{TcCom, Message as BMessage};
use time::PolledTimer;
use ui_com::{UiCom, Message as CMessage};

use crate::trigger::Trigger;

const KEEPALIVE_SEND_INTERVAL_US: u64 = 10_000;
const KEEPALIVE_MAX_US: u64 = 20_000;

#[entry]
unsafe fn main() -> ! {
    let pac = pac::Peripherals::steal();
    system_init(&pac);
    time::init(&pac);
    rgb::init(&pac);
    //interrupter::init(&pac);
    //let mut trigger = Trigger::new(&pac);
    let mut backpack = TcCom::new(&pac, 10_000_000);
    let mut control = UiCom::new(&pac, 160_000_000); 

    rgb::set_color(&pac, rgb::COLOR_STARTUP);
    if let Err(()) = backpack.handshake(&pac, 5_000_000) {
        fatal_error(&pac);
    }

    rgb::set_color(&pac, rgb::COLOR_IDLE);

    
    let t_now = time::time_us(&pac);
    let mut t_last_keepalive_send = 0;
    let mut t_last_keepalive_receive = t_now;
    
    /*const WICK_TIME: u64 = 500;
    const DECAY_TIME: u64 = 500;
    let mut ramp_time: u64 = 1000;
    let mut break_time: u64 = 400_000;
    let mut burst_count: u8 = 1;
    let mut burst_index: u8 = 0;

    let mut firing: bool = false;
    let mut in_break: bool = false;
    let mut break_timer = PolledTimer::new(0, &pac);
    */
    loop {
        let t_now = time::time_us(&pac);

        let dt_keepalive_send = t_now - t_last_keepalive_send;
        if dt_keepalive_send >= KEEPALIVE_SEND_INTERVAL_US {
            backpack.send(&pac, BMessage::KeepAlive);
            t_last_keepalive_send = t_now;
        }

        while let Some(message) = backpack.check(&pac) {
            match message {
                BMessage::KeepAlive => {
                    t_last_keepalive_receive = t_now;
                },
                BMessage::Error => {
                    fatal_error(&pac);
                },
                BMessage::LowBattery => {
                    low_battery(&pac);
                },
                BMessage::ReportChargeVoltage(voltage) => {
                    control.send(&pac, CMessage::ReportChargeVoltage(voltage));
                },
                _ => {}
            }
        }

        let dt_keepalive_receive = t_now - t_last_keepalive_receive;
        if dt_keepalive_receive > KEEPALIVE_MAX_US {
            fatal_error(&pac);
        }

        while let Some(message) = control.check(&pac) {
            match message {
                CMessage::CommandChargeVoltage(voltage) => {
                    backpack.send(&pac, BMessage::SetChargeVoltage(voltage as u16));
                },/*
                CMessage::CommandRampAmpPct(percent) => {
                    backpack.send(&pac, BMessage::SetRampScale(percent));
                },
                CMessage::CommandStarburstPct(percent) => {
                    backpack.send(&pac, BMessage::SetStarburstScale(percent));
                },
                CMessage::CommandRampTime(time) => {
                    ramp_time = time as u64;
                    backpack.send(&pac, BMessage::SetRampTime(time as u16));
                },
                CMessage::CommandStarburstTime(time) => {
                    backpack.send(&pac, BMessage::SetStarburstTime(time as u16));
                },
                CMessage::CommandBurstCount(count) => {
                    burst_count = count;
                },
                CMessage::CommandBreakTime(time) => {
                    break_time = time as u64 * 1000;
                }*/
                _ => {}
            }
        }

        /*if !firing && trigger.check(&pac) {
            backpack.send(&pac, BMessage::Start);
            time::delay_us(&pac, 1);
            interrupter::start(&pac, (ramp_time + WICK_TIME + DECAY_TIME) as u16);
            rgb::set_color(&pac, rgb::COLOR_FIRE);
            firing = true;
            in_break = false;
            burst_index = 1;
        }

        if firing && !trigger.on_cooldown(&pac) && !interrupter::is_active(&pac) {
            if !in_break {
                if burst_index == burst_count {
                    firing = false;
                    rgb::set_color(&pac, rgb::COLOR_IDLE);
                } else {
                    in_break = true;
                    break_timer.reset_with_period(&pac, break_time);
                }
            } else {
                if break_timer.check(&pac) {
                    backpack.send(&pac, BMessage::Start);
                    time::delay_us(&pac, 1);
                    interrupter::start(&pac, (ramp_time + WICK_TIME + DECAY_TIME) as u16);
                    burst_index += 1;
                    in_break = false;
                }
            }
        }*/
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
