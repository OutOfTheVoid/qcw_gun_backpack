use core::task::Poll;

use alloc::format;
use stm32g4::stm32g474::Peripherals;
use ui_com::{Message, UiCom};
use time::PolledTimer;

use crate::{debug_led, vfd::{self, Framebuffer}};
struct EncoderState {
    last_a: bool,
    last_b: bool,
    accumulator: i32,
}

impl EncoderState {
    fn init(a: bool, b: bool) -> Self {
        Self {
            last_a: a,
            last_b: b,
            accumulator: 0,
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
        self.accumulator += delta;
        if self.accumulator > 4 {
            self.accumulator -= 4;
            1
        } else if self.accumulator < -4 {
            self.accumulator += 4;
            -1
        } else {
            0
        }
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
const UPDATE_BREAK_TIME              : u32 = 1 << 7;

pub struct ControlPanel {
    encoders: [EncoderState; 7],

    bus_voltage: RangedCounter,
    ramp_time: RangedCounter,
    ramp_amp: RangedCounter,
    starburst_time: RangedCounter,
    starburst_pct: RangedCounter,
    burst_cnt: RangedCounter,
    break_time: RangedCounter,

    display_reset_timer: PolledTimer,

    charge_voltage: u32,

    ui_com: UiCom,
    update: u32,
}

/*
PA0: ENC1_A
PA1: ENC1_B

PA2: ENC2_A
PA3: ENC2_B

PA4: ENC3_A
PA5: ENC3_B

PA6: ENC4_A
PA7: ENC4_B

PB0: ENC5_A
PB1: ENC5_B

PB10: ENC6_A
PB11: ENC6_B

PB12: ENC7_A
PB13: ENC7_B
*/

impl ControlPanel {
    pub fn init(pac: &Peripherals) -> Self {
        Self::init_gpio(pac);
        vfd::reset(pac);
        let (a, b) = ( pac.GPIOA.idr().read().idr0().bit_is_set(),  pac.GPIOA.idr().read().idr1().bit_is_set());
        let (c, d) = ( pac.GPIOA.idr().read().idr2().bit_is_set(),  pac.GPIOA.idr().read().idr3().bit_is_set());
        let (e, f) = ( pac.GPIOA.idr().read().idr4().bit_is_set(),  pac.GPIOA.idr().read().idr5().bit_is_set());
        let (g, h) = ( pac.GPIOA.idr().read().idr6().bit_is_set(),  pac.GPIOA.idr().read().idr7().bit_is_set());
        let (i, j) = ( pac.GPIOB.idr().read().idr0().bit_is_set(),  pac.GPIOB.idr().read().idr1().bit_is_set());
        let (k, l) = (pac.GPIOB.idr().read().idr10().bit_is_set(), pac.GPIOB.idr().read().idr11().bit_is_set());
        let (m, n) = (pac.GPIOB.idr().read().idr12().bit_is_set(), pac.GPIOB.idr().read().idr13().bit_is_set());
        Self {
            encoders: [
                EncoderState::init(a, b),
                EncoderState::init(c, d),
                EncoderState::init(e, f),
                EncoderState::init(g, h),
                EncoderState::init(i, j),
                EncoderState::init(k, l),
                EncoderState::init(m, n),
            ],

            display_reset_timer: PolledTimer::new(500_000, pac),

            bus_voltage: RangedCounter::new(0, 300),
            ramp_time: RangedCounter::new(1000, 20_000),
            ramp_amp: RangedCounter::new(50, 100),
            starburst_time: RangedCounter::new(0, 2000),
            starburst_pct: RangedCounter::new(0, 50),
            burst_cnt: RangedCounter::new(1, 3),
            break_time: RangedCounter { min: 40, max: 400, value: 400 },
            
            charge_voltage: 0,
            ui_com: UiCom::new(pac, 160_000_000),
            update:
                UPDATE_COMMANDED_BUS_VOLTAGE |
                UPDATE_RAMP_TIME |
                UDPATE_RAMP_AMPLITUDE |
                UPDATE_STARBURST_TIME |
                UPDATE_STARBURST_PCT |
                UPDATE_BREAK_TIME |
                UPDATE_BURST_COUNT,
        }
    }

    pub fn update(&mut self, pac: &Peripherals) -> Result<(), &str> {
        let (a, b) = (pac.GPIOA.idr().read().idr0().bit_is_set(),  pac.GPIOA.idr().read().idr1().bit_is_set() );
        let (c, d) = (pac.GPIOA.idr().read().idr2().bit_is_set(),  pac.GPIOA.idr().read().idr3().bit_is_set() );
        let (e, f) = (pac.GPIOA.idr().read().idr4().bit_is_set(),  pac.GPIOA.idr().read().idr5().bit_is_set() );
        let (g, h) = (pac.GPIOA.idr().read().idr6().bit_is_set(),  pac.GPIOA.idr().read().idr7().bit_is_set() );
        let (i, j) = (pac.GPIOB.idr().read().idr0().bit_is_set(),  pac.GPIOB.idr().read().idr1().bit_is_set() );
        let (k, l) = (pac.GPIOB.idr().read().idr10().bit_is_set(), pac.GPIOB.idr().read().idr11().bit_is_set());
        let (m, n) = (pac.GPIOB.idr().read().idr12().bit_is_set(), pac.GPIOB.idr().read().idr13().bit_is_set());
        
        let d_enc_1 = self.encoders[0].update(a, b);
        let d_enc_2 = self.encoders[1].update(c, d);
        let d_enc_3 = self.encoders[2].update(e, f);
        let d_enc_4 = self.encoders[3].update(i, j);
        let d_enc_5 = self.encoders[4].update(h, g);
        let d_enc_6 = self.encoders[5].update(k, l);
        let d_enc_7 = self.encoders[6].update(m, n);

        if d_enc_1 != 0 {
            self.bus_voltage.update(d_enc_1 * 10);
            self.update |= UPDATE_COMMANDED_BUS_VOLTAGE;
        }

        if d_enc_2 != 0 {
            self.ramp_time.update(d_enc_2 * 100);
            self.update |= UPDATE_RAMP_TIME;
        }

        if d_enc_3 != 0 {
            self.ramp_amp.update(d_enc_3 * 2);
            self.update |= UDPATE_RAMP_AMPLITUDE
        }

        if d_enc_4 != 0 {
            self.starburst_time.update(d_enc_4 * 50);
            self.update |= UPDATE_STARBURST_TIME;
        }

        if d_enc_6 != 0 {
            self.starburst_pct.update(d_enc_6 * 2);
            self.update |= UPDATE_STARBURST_PCT
        }

        if d_enc_5 != 0 {
            self.burst_cnt.update(d_enc_5);
            self.update |= UPDATE_BURST_COUNT;
        }

        if d_enc_7 != 0 {
            self.break_time.update(d_enc_7 * 20);
            self.update |= UPDATE_BREAK_TIME;
        }

        /*
          E1  [Display 1]
          E2  [         ]  E3

          E4  [Display 2]  E6
          E5  [         ]  E7
         */

        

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
            fb.write_string(0, 0, &format!("VBus: {}V", self.bus_voltage.get()));
            fb.write_string(12, 0, &format!("({}V)", self.charge_voltage));
            fb.write_string(0, 1, &format!("Ramp: {}.{}ms,", self.ramp_time.get() / 1000, (self.ramp_time.get() % 1000) / 100));
            fb.write_string(15, 1, &format!("{}%", self.ramp_amp.get()));
            fb.write_string(0, 2, &format!("Star: {}.{}ms,", self.starburst_time.get() / 1000, (self.starburst_time.get() % 1000) / 100));
            fb.write_string(15, 2, &format!("{}%", self.starburst_pct.get()));
            fb.write_string(0, 3, &format!("Burst: {}", self.burst_cnt.get()));
            fb.write_string(9, 3, &format!("Toff: {}ms", self.break_time.get()));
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
                .moder12().input()
                .moder13().input()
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
                .pupdr12().pull_up()
                .pupdr13().pull_up()
        });
    }
}


