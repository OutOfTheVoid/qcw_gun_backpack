use stm32g4::stm32g474::Peripherals;

pub fn setup(pac: &Peripherals) {
    pac.GPIOA.moder().modify(|_, w| w.moder8().output());
    pac.GPIOA.otyper().modify(|_, w| w.ot8().push_pull());
}

pub fn set(pac: &Peripherals, state: bool) {
    pac.GPIOA.odr().modify(|_, w| {
        if state {
            w.odr8().set_bit()
        } else {
            w.odr8().clear_bit()
        }
    });
}

