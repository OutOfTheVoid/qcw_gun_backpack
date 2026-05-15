#![allow(unused)]
#![no_std]
#![no_main]

use stm32g4::stm32g474::Peripherals;

mod polled_timer;
pub use polled_timer::*;

pub fn init(pac: &Peripherals) {
    pac.TIM2.cr1().write(|w| {
        w
            .ckd().div1()
            .arpe().enabled()
            .dir().up()
            .cen().disabled()
    }); // clocked at 160 Mhz
    pac.TIM2.psc().write(|w| w.psc().set(159)); // divided by 160 - 1 Mhz
    pac.TIM2.arr().write(|w| w.arr().set(1_000_000));
    pac.TIM2.cnt().write(|w| w.cnt().set(0));
    pac.TIM2.cr2().write(|w| unsafe { w.mms().bits(0b010) });
    pac.TIM2.egr().write(|w| w.ug().update());

    pac.TIM5.cr1().write(|w| {
        w
            .cen().disabled()
            .dir().up()
            .arpe().enabled()
            .ckd().div1()
    });
    pac.TIM5.smcr().write(|w| unsafe {
        w
            .ts().bits(1)
            .etf().no_filter()
            .etp().not_inverted()
            .etps().div1()
            .msm().no_sync()
            .sms().bits(0b111)
    });
    pac.TIM5.arr().write(|w| w.arr().set(0xFFFF_FFFF));
    pac.TIM5.cnt().write(|w| w.cnt().set(0));
    pac.TIM5.cr1().write(|w| {
        w
            .ckd().div1()
            .cen().enabled()
    });

    pac.TIM2.cr1().modify(|_, w| w.cen().enabled());
}

pub fn time_us(pac: &Peripherals) -> u64 {
    let mut sc_a = pac.TIM5.cnt().read().cnt().bits();
    loop {
        let usc = pac.TIM2.cnt().read().bits();
        let sc_b = pac.TIM5.cnt().read().cnt().bits();
        if sc_a == sc_b {
            return (sc_a as u64 * 1_000_000) + usc as u64;
        }
        sc_a = sc_b;
    }
}

pub fn time_ms(pac: &Peripherals) -> u64 {
    time_us(pac) / 1000
}

pub fn time_s(pac: &Peripherals) -> u32 {
    pac.TIM5.cnt().read().bits()
}

pub fn delay_us(pac: &Peripherals, delay: u64) {
    let now = time_us(pac);
    let end = now + delay;
    while time_us(pac) < end {}
}
