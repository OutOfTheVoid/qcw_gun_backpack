use alloc::format;
use stm32g4::stm32g474::Peripherals;
use ui_com::{Message, UiCom};

use crate::vfd::{self, Framebuffer};
struct EncoderState {
    last_a: bool,
    last_b: bool,
}

impl EncoderState {
    fn init(a: bool, b: bool) -> Self {
        Self {
            last_a: a,
            last_b: b
        }
    }

    /*
     (0, 0)
     (0, 1)
     (1, 1)
     (1, 0)
     (0, 0)
     */

    fn update(&mut self, a: bool, b: bool) -> i32 {
        let delta = match ((self.last_a, self.last_b), (a, b)) {
            ((false, false), (false, true )) =>  1,
            ((false, true ), (true , true )) =>  1,
            ((true , true ), (true , false)) =>  1,
            ((true , false), (false, false)) =>  1,
            ((false, false), (true , false)) => -1,
            ((true , false), (true , true )) => -1,
            ((true , true ), (false, true )) => -1,
            ((false, true ), (false, false)) => -1,
            _ => 0
        };
        self.last_a = a;
        self.last_b = b;
        delta
    }
}

pub struct RangedCounter {
    min: i32,
    max: i32,
    value: i32,
}

impl RangedCounter {
    pub fn new(min: i32, max: i32) -> Self {
        Self {
            min, max, value: min
        }
    }

    pub fn update(&mut self, delta: i32) -> bool {
        self.value += delta;
        self.value = self.value.max(self.min);
        self.value = self.value.min(self.max);
        delta != 0
    }

    pub fn get(&self) -> i32 {
        self.value
    }
}

const UPDATE_COMMANDED_BUS_VOLTAGE   : u32 = 1 << 0;
const UPDATE_REPORTED_BUS_VOLTAGE    : u32 = 1 << 1;
const UPDATE_RAMP_TIME               : u32 = 1 << 2;
const UDPATE_RAMP_AMPLITUDE          : u32 = 1 << 3;
const UPDATE_STARBURST_TIME          : u32 = 1 << 4;
const UPDATE_STARBURST_PCT           : u32 = 1 << 5;
const UPDATE_BURST_COUNT             : u32 = 1 << 6;

pub struct ControlPanel {
    bus_voltage_encoder: EncoderState,
    ramp_time_encoder: EncoderState,
    ramp_amplitude_encoder: EncoderState,
    starburst_time_encoder: EncoderState,
    starburst_pct_encoder: EncoderState,
    burst_count_encoder: EncoderState,

    bus_voltage: RangedCounter,
    ramp_time: RangedCounter,
    ramp_amp: RangedCounter,
    starburst_time: RangedCounter,
    starburst_pct: RangedCounter,
    burst_cnt: RangedCounter,

    charge_voltage: u32,

    ui_com: UiCom,
    update: u32,
}

/*
PA0: BUS_VOLTAGE_A
PA1: BUS_VOLTAGE_B

PA2: RAMP_TIME_A
PA3: RAMP_TIME_B

PA4: RAMP_AMP_A
PA5: RAMP_AMP_B

PA6: STARBURST_TIME_A
PA7: STARBURST_TIME_B

PB0: STARBURST_PCT_A
PB1: STARBURST_PCT_B

PB10: BURST_COUNT_A
PB11: BURST_COUNT_B
*/

impl ControlPanel {
    pub fn init(pac: &Peripherals) -> Self {
        Self::init_gpio(pac);
        let (a, b) = ( pac.GPIOA.idr().read().idr0().bit_is_set(),  pac.GPIOA.idr().read().idr1().bit_is_set());
        let (c, d) = ( pac.GPIOA.idr().read().idr2().bit_is_set(),  pac.GPIOA.idr().read().idr3().bit_is_set());
        let (e, f) = ( pac.GPIOA.idr().read().idr4().bit_is_set(),  pac.GPIOA.idr().read().idr5().bit_is_set());
        let (g, h) = ( pac.GPIOA.idr().read().idr6().bit_is_set(),  pac.GPIOA.idr().read().idr7().bit_is_set());
        let (i, j) = ( pac.GPIOB.idr().read().idr0().bit_is_set(),  pac.GPIOB.idr().read().idr1().bit_is_set());
        let (k, l) = (pac.GPIOB.idr().read().idr10().bit_is_set(), pac.GPIOB.idr().read().idr11().bit_is_set());
        Self {
            bus_voltage_encoder: EncoderState::init(a, b),
            ramp_time_encoder: EncoderState::init(c, d),
            ramp_amplitude_encoder: EncoderState::init(e, f),
            starburst_time_encoder: EncoderState::init(g, h),
            starburst_pct_encoder: EncoderState::init(i, j),
            burst_count_encoder: EncoderState::init(k, l),

            bus_voltage: RangedCounter::new(0, 300),
            ramp_time: RangedCounter::new(1000, 20_000),
            ramp_amp: RangedCounter::new(50, 100),
            starburst_time: RangedCounter::new(0, 2000),
            starburst_pct: RangedCounter::new(0, 50),
            burst_cnt: RangedCounter::new(0, 5),
            
            charge_voltage: 0,
            ui_com: UiCom::new(pac, 160_000_000),
            update: UPDATE_COMMANDED_BUS_VOLTAGE | UPDATE_RAMP_TIME,
        }
    }

    pub fn update(&mut self, pac: &Peripherals) -> Result<(), &str> {
        let (a, b) = (pac.GPIOA.idr().read().idr0().bit_is_set(), pac.GPIOA.idr().read().idr1().bit_is_set());
        let (c, d) = (pac.GPIOA.idr().read().idr1().bit_is_set(), pac.GPIOA.idr().read().idr2().bit_is_set());
        let (e, f) = ( pac.GPIOA.idr().read().idr4().bit_is_set(),  pac.GPIOA.idr().read().idr5().bit_is_set());
        let (g, h) = ( pac.GPIOA.idr().read().idr6().bit_is_set(),  pac.GPIOA.idr().read().idr7().bit_is_set());
        let (i, j) = ( pac.GPIOB.idr().read().idr0().bit_is_set(),  pac.GPIOB.idr().read().idr1().bit_is_set());
        let (k, l) = (pac.GPIOB.idr().read().idr10().bit_is_set(), pac.GPIOB.idr().read().idr11().bit_is_set());
        self.update |= if self.bus_voltage.update(self.bus_voltage_encoder.update(a, b)) { UPDATE_COMMANDED_BUS_VOLTAGE } else { 0 };
        self.update |= if self.ramp_time.update(self.ramp_time_encoder.update(c, d) * 500) { UPDATE_RAMP_TIME } else { 0 };
        self.update |= if self.ramp_amp.update(self.ramp_amplitude_encoder.update(e, f)) { UDPATE_RAMP_AMPLITUDE } else { 0 };
        self.update |= if self.starburst_time.update(self.starburst_time_encoder.update(g, h) * 10) { UPDATE_STARBURST_TIME } else { 0 };
        self.update |= if self.starburst_pct.update(self.starburst_pct_encoder.update(i, j)) { UPDATE_STARBURST_PCT } else { 0 };
        self.update |= if self.burst_cnt.update(self.burst_count_encoder.update(i, j)) { UPDATE_BURST_COUNT } else { 0 };

        while let Some(message) = self.ui_com.check(pac) {
            match message {
                Message::ReportChargeVoltage(charge_voltage) => {
                    self.charge_voltage = charge_voltage;
                    self.update |= UPDATE_REPORTED_BUS_VOLTAGE;
                },
                Message::Error => return Err("Communication Error"),
                _ => {}
            }
        }

        if self.update != 0 {
            if self.update & UPDATE_COMMANDED_BUS_VOLTAGE != 0 {
                self.ui_com.send(pac, Message::CommandChargeVoltage(self.bus_voltage.get() as u32));
            }

            if self.update & UPDATE_RAMP_TIME != 0 {
                self.ui_com.send(pac, Message::CommandRampTime(self.ramp_time.get() as u32));
            }

            if self.update & UDPATE_RAMP_AMPLITUDE != 0 {
                self.ui_com.send(pac, Message::CommandRampAmpPct(self.ramp_amp.get() as u8));
            }

            if self.update & UPDATE_STARBURST_TIME != 0 {
                self.ui_com.send(pac, Message::CommandStarburstTime(self.starburst_time.get() as u32));
            }

            if self.update & UPDATE_STARBURST_PCT != 0 {
                self.ui_com.send(pac, Message::CommandStarburstPct(self.starburst_pct.get() as u8));
            }

            if self.update & UPDATE_BURST_COUNT != 0 {
                self.ui_com.send(pac, Message::CommandBurstCount(self.burst_cnt.get() as u8));
            }

            let mut fb = Framebuffer::new();
            fb.write_string(0, 0, &format!("VBUS: {}V", self.bus_voltage.get()));
            fb.write_string(13, 0, &format!("| {}V", self.bus_voltage.get()));
            fb.write_string(0, 1, &format!("Ramp: {}.{}ms,", self.ramp_time.get() / 1000, (self.ramp_time.get() % 1000) / 100));
            fb.write_string(13, 1, &format!(" {}%", self.ramp_amp.get()));
            fb.write_string(0, 2, &format!("Star: {}.{}ms", self.starburst_time.get() / 1000, (self.starburst_time.get() % 1000) / 100));
            fb.write_string(13, 2, &format!(" {}%", self.starburst_pct.get()));
            fb.write_string(0, 3, &format!("Burst Count: {}", self.burst_cnt.get()));
            vfd::present(pac, &fb);
            self.update = 0;
        }

        Ok(())
    }

    fn init_gpio(pac: &Peripherals) {
        pac.GPIOA.moder().modify(|_, w| {
            w
                .moder0().input()
                .moder1().input()
                .moder2().input()
                .moder3().input()
                .moder4().input()
                .moder5().input()
                .moder6().input()
                .moder7().input()
        });
        pac.GPIOB.moder().modify(|_, w| {
            w
                .moder0().input()
                .moder1().input()
                .moder10().input()
                .moder11().input()
        });
        pac.GPIOA.pupdr().modify(|_, w| {
            w
                .pupdr0().pull_up()
                .pupdr1().pull_up()
                .pupdr2().pull_up()
                .pupdr3().pull_up()
                .pupdr4().pull_up()
                .pupdr5().pull_up()
                .pupdr6().pull_up()
                .pupdr7().pull_up()
        });
        pac.GPIOB.pupdr().modify(|_, w| {
            w
                .pupdr0().pull_up()
                .pupdr1().pull_up()
                .pupdr10().pull_up()
                .pupdr11().pull_up()
        });
    }
}


