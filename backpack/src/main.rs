#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use rgb::{COLOR_CHARGE, COLOR_FIRE, COLOR_IDLE};
use stm32g4::stm32g474 as pac;
use pac::Peripherals;

mod init;
mod debug_led;
mod psfb;
mod qcw_buck;
mod voltage_monitor;

use init::*;

use tc_com::{TcCom, Message};
use time::{self, PolledTimer};

const KEEPALIVE_SEND_INTERVAL_US: u64 = 10_000;
const KEEPALIVE_MAX_US: u64 = 20_000;
const CHARGE_VOLTAGE_UPDATE_INTERVAL: u64 = 100_000;

#[entry]
unsafe fn main() -> ! {
    let pac = pac::Peripherals::steal();
    system_init(&pac);

    rgb::init(&pac);
    time::init(&pac);
    voltage_monitor::init(&pac);
    psfb::init(&pac);
    qcw_buck::init(&pac);
    qcw_buck::set_duty(&pac, 0);
    let mut com = TcCom::new(&pac, 160_000_000);

    rgb::set_color(&pac, rgb::COLOR_STARTUP);
    if let Err(_) = com.handshake(&pac, 5_000_000) {
        fatal_error(&pac);
    }
    rgb::set_color(&pac, rgb::COLOR_IDLE);

    

    let mut t_last_keepalive = time::time_us(&pac);
    let mut t_last_keepalive_sent = 0;
    let mut t_last_charge_voltage_update = t_last_keepalive;

    let mut power_state = PowerSystemState {
        buck_profile: None,
    };

    let mut system_params = SystemParameters {
        charge_voltage_target: 40,
        ramp_time: 1000,
        ramp_amp: 50,
        starburst_time: 0,
        starburst_percent: 0,
    };

    let mut go = false;

    loop {
        let t_now = time::time_us(&pac);

        update(&pac, &mut power_state, &system_params, go);
        go = false;

        let dt_keepalive_sent = t_now - t_last_keepalive_sent;
        if dt_keepalive_sent >= KEEPALIVE_SEND_INTERVAL_US {
            com.send(&pac, Message::KeepAlive);
            t_last_keepalive_sent = t_now;
        }

        while let Some(message) = com.check(&pac) {
            match message {
                Message::KeepAlive => {
                    t_last_keepalive = t_now;
                },
                Message::SetRampScale(scale) => {
                    system_params.ramp_amp = scale as u32;
                },
                Message::SetStarburstScale(scale) => {
                    system_params.starburst_percent = scale as u32;
                },
                Message::SetRampTime(time) => {
                    system_params.ramp_time = time as u32;
                },
                Message::SetStarburstTime(time) => {
                    system_params.starburst_time = time as u32;
                },
                Message::Start => {
                    go = true;
                },
                Message::SetChargeVoltage(voltage) => {
                    system_params.charge_voltage_target = voltage as u32;
                },
                Message::Error => fatal_error(&pac),
                _ => {}
            }
        }

        let dt_keepalive = t_now - t_last_keepalive;
        if dt_keepalive > KEEPALIVE_MAX_US {
            fatal_error(&pac);
        }

        let dt_charge_voltage_update = t_now - t_last_charge_voltage_update;
        if dt_charge_voltage_update >= CHARGE_VOLTAGE_UPDATE_INTERVAL {
            let bus_voltage = voltage_monitor::get_charge_v(&pac);
            com.send(&pac, Message::ReportChargeVoltage(bus_voltage));
            t_last_charge_voltage_update = t_now;
        }
    }
}

struct SystemParameters {
    charge_voltage_target: u32,
    ramp_time: u32,
    ramp_amp: u32,
    starburst_time: u32,
    starburst_percent: u32,
}

#[derive(Copy, Clone, Debug)]
enum BuckMode {
    Wick,
    Ramp,
    Sarburst,
    Decay,
}

struct BuckProfile {
    do_starburst: bool,

    mode: BuckMode,

    buck_timer: PolledTimer,
    dt_ramp: u64,
    dt_starburst: u64,
    dt_decay: u64,

    p_ramp_pre_starburst: u16,
    p_starburst: u16,
}

const WICK_TIME: u64 = 500;
const DECAY_TIME: u64 = 500;
const WICK_POWER: u16 = 0x2000;

impl SystemParameters {
    fn create_buck_profile(&self, pac: &Peripherals) -> BuckProfile {
        let ramp_power = ((self.ramp_amp * 0xFFFF) / 100) as u16;
        let do_starburst = self.starburst_time != 0;
        let p_ramp_pre_starburst = if do_starburst {
            ramp_power - (((ramp_power - WICK_POWER) as u32 * self.starburst_percent) / 100) as u16
        } else {
            ramp_power
        };

        BuckProfile {
            do_starburst,

            buck_timer: PolledTimer::new(WICK_TIME, pac),

            mode: BuckMode::Wick,

            dt_ramp: (self.ramp_time - self.starburst_time) as u64,
            dt_starburst: self.starburst_time as u64,
            dt_decay: DECAY_TIME,
            
            p_ramp_pre_starburst,
            p_starburst: ramp_power
        }
    }
}

struct PowerSystemState {
    buck_profile: Option<BuckProfile>,
}

const CHARGING_DUTY: u16 = 0x6000;

fn update(pac: &Peripherals, state: &mut PowerSystemState, system_params: &SystemParameters, start: bool) {
    let bus_voltage = voltage_monitor::get_charge_v(pac);
    let charging = bus_voltage < system_params.charge_voltage_target;
    psfb::set_duty(pac, if charging { CHARGING_DUTY } else { 0 });

    if state.buck_profile.is_none() {
        if start {
            state.buck_profile = Some(system_params.create_buck_profile(pac));
            rgb::set_color(pac, rgb::COLOR_FIRE);
        }
    }
    if let Some(profile) = &mut state.buck_profile {
        let mut end = false;
        let buck_power = match profile.mode {
            BuckMode::Wick => {
                if profile.buck_timer.check_and_roll_over_with_period(pac, profile.dt_ramp) {
                    profile.mode = BuckMode::Ramp;
                }
                WICK_POWER
            },
            BuckMode::Ramp => {
                let next_period = if profile.do_starburst { profile.dt_starburst } else { profile.dt_decay };
                let (ramp_done, t) = profile.buck_timer.check_and_roll_over_with_period_and_read(pac, next_period);
                if ramp_done {
                    profile.mode = if profile.do_starburst { BuckMode::Sarburst } else { BuckMode::Decay };
                    profile.p_ramp_pre_starburst
                } else {
                    (((profile.p_ramp_pre_starburst - WICK_POWER) as u64 * t) / profile.dt_ramp) as u16 + WICK_POWER
                }
            },
            BuckMode::Sarburst => {
                let (starburst_done, t) = profile.buck_timer.check_and_roll_over_with_period_and_read(pac, profile.dt_decay);
                if starburst_done {
                    profile.mode = BuckMode::Decay;
                    profile.p_starburst
                } else {
                    (((profile.p_starburst - profile.p_ramp_pre_starburst) as u64 * t) / profile.dt_starburst) as u16 + profile.p_ramp_pre_starburst
                }
            },
            BuckMode::Decay => {
                let (decay_done, t) = profile.buck_timer.check_and_read(pac);
                if decay_done {
                    end = true;
                    0
                } else {
                    (profile.p_starburst as u64 - (profile.p_starburst as u64 * t) / profile.dt_decay) as u16
                }
            },
        };
        qcw_buck::set_duty(pac, buck_power);
        if end {
            state.buck_profile = None;
            rgb::set_color(pac, rgb::COLOR_IDLE);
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

/*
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
*/
