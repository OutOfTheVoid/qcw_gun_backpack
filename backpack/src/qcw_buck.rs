use stm32g4::stm32g474::Peripherals;

/*
PB14 (AF 13)  - High Side      - HRTIM1_CHD1
PB15 (AF 13)  - Low  Side      - HRTIM1_CHD2
 */

pub fn init(pac: &Peripherals) {
    init_gpio(pac);
    init_hrtim(pac);
}

fn init_gpio(pac: &Peripherals) {
    pac.GPIOB.moder().modify(|_, w| {
        w
            .moder14().alternate()
            .moder15().alternate()
    });
    pac.GPIOB.afrh().modify(|_, w| {
        w
            .afrh14().af13()
            .afrh15().af13()
    });
    pac.GPIOB.ospeedr().modify(|_, w| {
        w
            .ospeedr14().high_speed()
            .ospeedr15().high_speed()
    });
    pac.GPIOB.otyper().modify(|_, w| {
        w
            .ot14().push_pull()
            .ot15().push_pull()
    });
}


const SWITCHING_FREQUENCY_HZ: u32 = 100_000;
const CLOCK_FREQUENCY: u32 = 160_000_000;
const PWM_PERIOD: u32 = CLOCK_FREQUENCY / SWITCHING_FREQUENCY_HZ;

fn init_hrtim(pac: &Peripherals) {
    // setup timer a at the system frequency (160 MHz), continuous, with preload enabled
    // to provide the buck pwm signals and set the running frequency, 100 kHz.
    pac.HRTIM_TIMD.cr().write(|w| {
        w
            .ckpsc().set(0b101)
            .cont().continuous()
            .preen().enabled()
            .trstu().enabled()
    });
    // reset counter value to 0
    pac.HRTIM_TIMD.cntr().write(|w| w.cnt().set(0));
    // period is set for the switching period
    pac.HRTIM_TIMD.perr().write(|w| w.per().set(PWM_PERIOD as u16));
    // set cmp1 initially to 0% dc to keep the low side switch on all the time
    pac.HRTIM_TIMD.cmp1r().write(|w| w.cmp().set(0));
    // set the high side switch and reset the low side switch on rollover
    pac.HRTIM_TIMD.set1r().write(|w| w.per().set_active());
    pac.HRTIM_TIMD.rst2r().write(|w| w.per().set_inactive());
    // reset the high side siwtch and set the low side switch on cmp1
    pac.HRTIM_TIMD.rst1r().write(|w| w.cmp1().set_inactive());
    pac.HRTIM_TIMD.set2r().write(|w| w.cmp1().set_active());
    // setup deadtime for safety
    pac.HRTIM_TIMD.dtr().write(|w| {
        w
            .dtprsc().set(0b011)
            .dtf().set(15)
            .dtr().set(15)
    });
    // enable deadtime
    pac.HRTIM_TIMD.outr().write(|w| w.dten().enabled());
    // enable the timer outputs
    pac.HRTIM_COMMON.oenr().modify(|_, w| {
        w
            .td1oen().enable()
            .td2oen().enable()
    });
    // update and enable the timer
    pac.HRTIM_COMMON.cr2().modify(|_, w| w.tdswu().update());
    pac.HRTIM_MASTER.cr().modify(|_, w| w.tdcen().enabled());
}

pub fn set_duty(pac: &Peripherals, duty: u16) {
    let cmp_value = (duty as u32 * PWM_PERIOD as u32) / 0xFFFF;
    let cmp_value_adjusted = if cmp_value < 3 { 0 } else { cmp_value };
    pac.HRTIM_TIMD.cmp1r().write(|w| w.cmp().set(cmp_value_adjusted as u16));
}

