use stm32g4::stm32g474::Peripherals;

/*
PB6 - AF7 - USART1_TX
PB7 - AF7 - USART1_RX
*/

pub fn init(pac: &Peripherals) {
    pac.GPIOB.afrl().modify(|_, w| {
        w
            .afrl6().af7()
            .afrl7().af7()
    });
    pac.GPIOB.moder().modify(|_, w| {
        w
            .moder6().alternate()
            .moder7().alternate()
    });
    pac.GPIOB.otyper().modify(|_, w| w.ot7().push_pull());
    pac.GPIOB.pupdr().modify(|_, w| w.pupdr7().pull_down());
}