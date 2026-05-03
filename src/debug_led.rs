use stm32g4::stm32g474::Peripherals;

pub fn setup(pac: &Peripherals) {
    pac.GPIOC.moder().modify(|_, w| w.moder6().output());
    pac.GPIOC.otyper().modify(|_, w| w.ot6().push_pull());
}

pub fn set(pac: &Peripherals, state: bool) {
    pac.GPIOC.odr().modify(|_, w| {
        if state {
            w.odr6().set_bit()
        } else {
            w.odr6().clear_bit()
        }
    });
}

