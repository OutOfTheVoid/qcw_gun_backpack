use stm32g4::stm32g474::Peripherals;

/*
Pin Assignments
===============

PB13 (analog) - Current Feedback - COMP5_INP

PA8  (AF 13)  - Leg A High       - HRTIM1_CHA1
PA9  (AF 13)  - Leg A Low        - HRTIM1_CHA2

PA10 (AF 13)  - Leg B High       - HRTIM1_CHB1
PA11 (AF 13)  - Leg B Low        - HRTIM1_CHB2
*/

pub fn init(pac: &Peripherals) {
    init_gpio(pac);
    init_cmp(pac);
    init_dac(pac);
    init_hrtim(pac);
    set_duty(pac, 0);
}

fn init_gpio(pac: &Peripherals) {
    pac.GPIOA.moder().modify(|_, w| {
        w
            .moder8().alternate()
            .moder9().alternate()
            .moder10().alternate()
            .moder11().alternate()
    });
    pac.GPIOA.afrh().modify(|_, w| {
        w
            .afrh8().af13()
            .afrh9().af13()
            .afrh10().af13()
            .afrh11().af13()
    });
    pac.GPIOA.ospeedr().modify(|_, w| {
        w
            .ospeedr8().high_speed()
            .ospeedr9().high_speed()
            .ospeedr10().high_speed()
            .ospeedr11().high_speed()
    });
    pac.GPIOA.otyper().modify(|_, w| {
        w
            .ot8().push_pull()
            .ot9().push_pull()
            .ot10().push_pull()
            .ot11().push_pull()
    });
    pac.GPIOB.moder().modify(|_, w| w.moder13().analog());
    pac.GPIOB.pupdr().modify(|_, w| w.pupdr13().floating());
}

fn init_cmp(pac: &Peripherals) {
    pac.COMP.c5csr().write(|w| unsafe {
        w
            .inpsel().variant(false) // pb13
            .inmsel().bits(0b100) // DAC4_CH1
            .brgen().clear_bit()
            .hyst().bits(0)
            .pol().clear_bit()
            .en().set_bit()
    });
}

const DAC_MAX_VALUE: u16 = 0x200;
const DAC_DECREMENT_VALUE: u16 = 0x002;

fn init_dac(pac: &Peripherals) {
    pac.DAC4.str1().write(|w| {
        w.stdir().decrement()
        .strstdata().set(DAC_MAX_VALUE)
        .stincdata().set(DAC_DECREMENT_VALUE)
    });
    pac.DAC4.stmodr().write(|w| {
        w
            .strsttrigsel1().hrtim_dac_reset1()
            .stinctrigsel1().hrtim_dac_step1()
    });
    pac.DAC4.mcr().write(|w| {
        w
            .mode1().normal_chip_no_buffer()
            .hfsel().more160mhz()
    });
    pac.DAC4.cr().write(|w| unsafe {
        w
            .tsel1().hrtim_dac_reset1()
            .ten1().enabled()
            .wave1().bits(0b11)
            .en1().enabled()
            .mamp1().amp4095()
    });
}

const SWITCHING_FREQUENCY_HZ: u32 = 100_000;
const CLOCK_FREQUENCY: u32 = 160_000_000;
const PWM_PERIOD: u32 = CLOCK_FREQUENCY / SWITCHING_FREQUENCY_HZ;
const MIN_DEADTIME: u32 = 4;
const BLANKING_TIME: u32 = 20;
const SLOPE_COMPENSATION_DECREMENT_PERIOD: u32 = (PWM_PERIOD - BLANKING_TIME) / 256; // go down 128 steps in a period

fn init_hrtim(pac: &Peripherals) {
    // setup timer a at the system frequency (160 MHz), continuous, push-pull, with preload enabled
    // to provide the fixed leg signal and set the running frequency, 100 kHz.
    //
    // note: the timer runs at 200 kHz since it needs to roll over every half period in push-pull mode
    pac.HRTIM_TIMA.cr().write(|w| {
        w
            .ckpsc().set(0b101)
            .cont().continuous()
            .pshpll().enabled()
            .preen().enabled()
            .trstu().enabled()
    });
    // reset counter value to 0
    pac.HRTIM_TIMA.cntr().write(|w| w.cnt().set(0));
    // period and cmp3 are set for 50% d.c.
    pac.HRTIM_TIMA.perr().write(|w| w.per().set(PWM_PERIOD as u16));
    pac.HRTIM_TIMA.cmp3r().write(|w| w.cmp().set((PWM_PERIOD - MIN_DEADTIME) as u16));
    // set the crossbar to active when the counter wraps around
    pac.HRTIM_TIMA.set1r().write(|w| w.per().set_active());
    pac.HRTIM_TIMA.set2r().write(|w| w.per().set_active());
    // reset the crossbar when we're at (period - deadtime)
    pac.HRTIM_TIMA.rst1r().write(|w| w.cmp3().set_inactive());
    pac.HRTIM_TIMA.rst2r().write(|w| w.cmp3().set_inactive());
    // setup deadtime for safety
    pac.HRTIM_TIMA.dtr().write(|w| {
        w
            .dtprsc().set(0b011)
            .dtf().set(4)
            .dtr().set(4)
    });
    // enable deadtime
    pac.HRTIM_TIMA.outr().modify(|_, w| {
        w
            .dten().enabled()
            .idlem1().clear_bit()
            .idlem2().set_bit()
    });
    //
    pac.HRTIM_TIMA.cmp2r().write(|w| w.cmp().set(SLOPE_COMPENSATION_DECREMENT_PERIOD as u16));
    pac.HRTIM_TIMA.cr2().modify(|_, w| {
        w
            .dcde().set_bit()
    });

    // setup timer b to run continuously in push-pull mode, with its counter reset by the current
    // comparator
    pac.HRTIM_TIMB.cr().write(|w| {
        w
            .ckpsc().set(0b101)
            .pshpll().set_bit()
            .preen().enabled()
            .cont().continuous()
            .retrig().enabled()
            .trstu().enabled()
    });
    // set the period to outlast the full switching period
    pac.HRTIM_TIMB.perr().write(|w| w.per().set(PWM_PERIOD as u16));
    // reset the counter
    pac.HRTIM_TIMB.cntr().write(|w| w.cnt().set(0));
    // setup timer b's counter to reset when timer a's counter resets
    pac.HRTIM_TIMB.rstr().write(|w| w.timacmp1().set_bit());
    // setup timer b's crossbar to set at 50% D.C. or when the current trip happens
    pac.HRTIM_TIMB.set1r().write(|w| w.update().set_active());
    pac.HRTIM_TIMB.set2r().write(|w| w.update().set_active());
    // reset timer b's crossbar when the counter is reset
    pac.HRTIM_TIMB.rst1r().write(|w| w.cmp3().set_inactive().extevnt4().set_inactive());
    pac.HRTIM_TIMB.rst2r().write(|w| w.cmp3().set_inactive().extevnt4().set_inactive());
    pac.HRTIM_TIMB.cmp3r().write(|w| w.cmp().set((PWM_PERIOD - MIN_DEADTIME) as u16));
    // set external event filter for noise
    pac.HRTIM_TIMB.eefr1().write(|w| w.ee4fltr().blank_reset_to_compare2());
    
    // set blanking window
    pac.HRTIM_TIMB.cmp2r().write(|w| w.cmp().set(BLANKING_TIME as u16));
    // setup deadtime for safety
    pac.HRTIM_TIMB.dtr().write(|w| {
        w
            .dtprsc().set(0b101)
            .dtf().set(4)
            .dtr().set(4)
    });
    // enable deadtime
    pac.HRTIM_TIMB.outr().write(|w| {
        w
            .dten().enabled()
            .idlem1().clear_bit()
            .idlem2().set_bit()
    });

    // setup comparator input
    pac.HRTIM_COMMON.eecr1().write(|w| {
        w
            .ee4src().src3()
            .ee4sns().active()
            .ee4pol().active_high()
            .ee4fast().asynchronous()
    });

    pac.HRTIM_COMMON.oenr().modify(|_, w| {
        w
            .ta1oen().enable()
            .ta2oen().enable()
            .tb1oen().enable()
            .tb2oen().enable()
    });
    set_duty(pac, 0);
    pac.HRTIM_COMMON.cr2().modify(|_, w| {
        w
            .taswu().update()
            .tbswu().update()
    });
    pac.HRTIM_MASTER.cr().modify(|_, w| {
        w
            .tacen().enabled()
            .tbcen().enabled()
    });
    
}

/// sets the maximum duty cycle of the PSFB (range: 0x0000 - 0xFFFF)
pub fn set_duty(pac: &Peripherals, duty: u16) {
    let period = (duty as u32 * PWM_PERIOD) >> 16;
    if period <= MIN_DEADTIME {
        pac.HRTIM_TIMA.cmp1r().write(|w| w.cmp().set(MIN_DEADTIME as u16));
        pac.HRTIM_COMMON.odisr().write(|w| {
            w
                .ta1odis().disable()
                .ta2odis().disable()
                .tb1odis().disable()
                .tb2odis().disable()
        });
    } else {
        pac.HRTIM_MASTER.cmp1r().write(|w| w.cmp().set(period as u16));
        if pac.HRTIM_COMMON.odsr().read().ta1ods().is_idle() {
            pac.HRTIM_COMMON.oenr().modify(|_, w| {
                w
                    .ta1oen().enable()
                    .ta2oen().enable()
                    .tb1oen().enable()
                    .tb2oen().enable()
            });
        }
    }
}
