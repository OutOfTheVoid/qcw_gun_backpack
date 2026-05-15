use stm32g4::stm32g474::Peripherals;

/*
PB14 - HRTIM1_CHD1 - AF13 - Gate Driver Enable
*/

pub fn init(pac: &Peripherals) {
    init_gpio(pac);
    init_timer(pac);
}

pub fn init_gpio(pac: &Peripherals) {
    pac.GPIOB.moder().modify(|_, w| w.moder14().alternate());
    pac.GPIOB.afrh().modify(|_, w| w.afrh14().af13());
    pac.GPIOB.otyper().modify(|_, w| w.ot14().push_pull());
    pac.GPIOB.ospeedr().modify(|_, w| w.ospeedr14().very_high_speed());
}

pub fn init_timer(pac: &Peripherals) {
    pac.HRTIM_TIMD.cr().write(|w| {
        w
            .ckpsc().set(0b111)// 10MHz / 4 = 2.5 MHz
            .cont().single_shot()
    });
    pac.HRTIM_TIMD.set1r().write(|w| w.update().set_active());
    pac.HRTIM_TIMD.cmp1r().write(|w| w.cmp().set(3));
    pac.HRTIM_TIMD.rst1r().write(|w| w.per().set_inactive().update().set_inactive());
    pac.HRTIM_TIMD.set1r().write(|w| w.cmp1().set_active());
    pac.HRTIM_COMMON.oenr().write(|w| w.td1oen().enable());
    pac.HRTIM_MASTER.cr().modify(|_, w| w.tdcen().enabled());
}

pub fn is_active(pac: &Peripherals) -> bool {
    pac.GPIOB.idr().read().idr14().is_high()
}

pub fn start(pac: &Peripherals, time_us: u16) {
    let clocks = ((time_us as u32 * 5) >> 2) as u16;
    pac.HRTIM_TIMD.perr().write(|w| w.per().set(clocks));
    pac.HRTIM_COMMON.cr2().modify(|_, w| w.tdrst().reset());
}
