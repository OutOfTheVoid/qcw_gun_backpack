#![allow(unused)]
#![no_std]
#![no_main]

use stm32g4::stm32g474::Peripherals;

/*
PA6 - TIM3_CH1 - AF2 - Red
PA7 - TIM3_CH2 - AF2 - Green
PB0 - TIM3_CH3 - AF2 - Blue
*/

pub fn init(pac: &Peripherals) {
    init_gpio(pac);
    init_timer(pac);
    set_color(pac, (0, 0, 0));
}

fn init_gpio(pac: &Peripherals) {
    pac.GPIOA.moder().modify(|_, w| {
        w
            .moder6().alternate()
            .moder7().alternate()
    });
    pac.GPIOB.moder().modify(|_, w| w.moder0().alternate());
    pac.GPIOA.afrl().modify(|_, w| {
        w
            .afrl6().af2()
            .afrl7().af2()
    });
    pac.GPIOB.afrl().modify(|_, w| w.afrl0().af2());
    pac.GPIOA.otyper().modify(|_, w| {
        w
            .ot6().open_drain()
            .ot7().open_drain()
    });
    pac.GPIOB.otyper().modify(|_, w| w.ot0().open_drain());
    pac.GPIOA.ospeedr().modify(|_, w| {
        w
            .ospeedr6().low_speed()
            .ospeedr7().low_speed()
    });
    pac.GPIOB.ospeedr().modify(|_, w| w.ospeedr0().low_speed());
}

fn init_timer(pac: &Peripherals) {
    pac.TIM3.cnt().write(|w| w.cnt().set(0));
    // 160 MHz / 625 = 256 kHz
    pac.TIM3.psc().write(|w| w.psc().set(625));
    // 256 kHz / 256 = 1 kHz
    pac.TIM3.arr().write(|w| w.arr().set(255));

    // enable outputs 1-3 inverted
    pac.TIM3.ccer().write(|w| {
        w
            .cc1e().enabled()
            .cc2e().enabled()
            .cc3e().enabled()
            .cc1p().set_bit()
            .cc2p().set_bit()
            .cc3p().set_bit()
    });
    pac.TIM3.ccmr1_output().write(|w| {
        w
            .oc1m().pwm_mode1()
            .oc1m_3().normal()
            .oc2m().pwm_mode1()
            .oc2m_3().normal()
    });
    pac.TIM3.ccmr2_output().write(|w| {
        w
            .oc3m().pwm_mode1()
            .oc3m_3().normal()
    });
    // upcounting with auto-reload preload enabled
    pac.TIM3.cr1().write(|w| {
        w
            .dir().up()
            .cen().enabled()
    });
    pac.TIM3.egr().write(|w| w.ug().update());
}

pub const COLOR_OFF           :(u8, u8, u8) = (  0,   0,   0);

pub const COLOR_STARTUP       :(u8, u8, u8) = (  0, 128, 255);
pub const COLOR_IDLE          :(u8, u8, u8) = (128,  32, 255);
pub const COLOR_CHARGE        :(u8, u8, u8) = (128, 128, 255);

pub const COLOR_FIRE          :(u8, u8, u8) = (255, 255, 255);

pub const COLOR_ERROR         :(u8, u8, u8) = (128,   0,   0);

pub const COLOR_LOW_BATTERY_A :(u8, u8, u8) = (255,   0,   0);
pub const COLOR_LOW_BATTERY_B :(u8, u8, u8) = (  0, 255,   0);

pub fn set_color(pac: &Peripherals, color: (u8, u8, u8)) {
    pac.TIM3.ccr1().write(|w| w.ccr().set(color.0 as u32));
    pac.TIM3.ccr2().write(|w| w.ccr().set(color.1 as u32));
    pac.TIM3.ccr3().write(|w| w.ccr().set(color.2 as u32));
}
