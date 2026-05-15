use cortex_m::asm::nop;
use stm32g4::stm32g474::Peripherals;

/*
PA0 - ADC12_IN1 (ADC1) - battery voltage monitor
PA1 - ADC12_IN2 (ADC2) - charge voltage monitor
*/

pub fn init(pac: &Peripherals) {
    init_gpio(pac);
    init_adc(pac);
}

fn init_gpio(pac: &Peripherals) {
    pac.GPIOA.moder().modify(|_, w| {
        w
            .moder0().analog()
            .moder1().analog()
    });
}

fn init_adc(pac: &Peripherals) {
    // setup vref
    pac.VREFBUF.csr().modify(|_, w| {
        w
            .envr().clear_bit()
            .hiz().set_bit()
    });
    // setup clock
    pac.ADC12_COMMON.ccr().write(|w| unsafe {
        w
            .vrefen().set_bit()
            .ckmode().sync_div4()
            .presc().bits(0)
            .dual().independent()
    });
    // exit deep powerdown
    pac.ADC1.cr().modify(|_, w| w.deeppwd().clear_bit());
    pac.ADC1.cr().modify(|_, w| w.advregen().enabled());
    pac.ADC2.cr().modify(|_, w| w.deeppwd().clear_bit());
    pac.ADC2.cr().modify(|_, w| w.advregen().enabled());
    for _ in 0..10_000 {
        nop();
    }
    // calibrate for single-ended mode
    pac.ADC1.cr().modify(|_, w| {
        w
            .adcaldif().single_ended()
            .adcal().start_calibration()
    });
     pac.ADC2.cr().modify(|_, w| {
        w
            .adcaldif().single_ended()
            .adcal().start_calibration()
    });
    for _ in 0..100 {
        nop();
    }
    while pac.ADC1.cr().read().adcal().is_calibrating() {}
    while pac.ADC2.cr().read().adcal().is_calibrating() {}
    // configure the adc to read our voltages
    pac.ADC1.cfgr().write(|w| {
        w
            .align().right()
            .cont().continuous()
            .res().bits12()
            .ovrmod().overwrite()
    });
    pac.ADC2.cfgr().write(|w| {
        w
            .align().right()
            .cont().continuous()
            .res().bits12()
            .ovrmod().overwrite()
    });
    // setup 16x oversampling for the battery voltage
    pac.ADC1.cfgr2().write(|w| {
        w
            .rovse().enabled()
            .trovs().automatic()
            .ovsr().os4()
            .ovss().no_shift()
    });
    // setup 4x oversampling for the charging voltage
    pac.ADC2.cfgr2().write(|w| {
        w
            .rovse().enabled()
            .trovs().automatic()
            .ovsr().os4()
            .ovss().no_shift()
    });
    // configure sample time for each adc
    pac.ADC1.smpr1().write(|w| w.smp0().cycles640_5());
    pac.ADC2.smpr1().write(|w| w.smp0().cycles640_5());
    // setup samples
    pac.ADC1.sqr1().write(|w| unsafe {
        w
            .sq1().bits(1)
            .l().set(0)
    });
    pac.ADC2.sqr1().write(|w| unsafe {
        w
            .sq1().bits(2)
            .l().set(0)
    });
    pac.ADC1.isr().write(|w| {
        w
            .adrdy().clear_bit_by_one()
            .eos().clear_bit_by_one()
    });
    pac.ADC2.isr().write(|w| {
        w
            .adrdy().clear_bit_by_one()
            .eos().clear_bit_by_one()
    });
    pac.ADC1.cr().modify(|_, w| w.aden().enabled());
    pac.ADC2.cr().modify(|_, w| w.aden().enabled());
    for _ in 0..100 {
        nop();
    }
    while pac.ADC1.isr().read().adrdy().is_not_ready() {}
    while pac.ADC2.isr().read().adrdy().is_not_ready() {}
    for _ in 0..100 {
        nop();
    }
    pac.ADC1.cr().modify(|_, w| w.adstart().start_conversion());
    pac.ADC2.cr().modify(|_, w| w.adstart().start_conversion());
}

pub fn get_battery_mv(pac: &Peripherals) -> u32 {
    ((pac.ADC1.dr().read().bits() as u32) * 24_000) / 0xFFFF
}

pub fn get_charge_v(pac: &Peripherals) -> u32 {
    ((pac.ADC2.dr().read().bits() as u32) * 400) / 0x2698
}

