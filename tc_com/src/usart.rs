use stm32g4::stm32g474::Peripherals;

/*
PB6 - AF7 - USART1_TX
PB7 - AF7 - USART1_RX
*/

const BAUD_RATE: u32 = 100_000;

pub fn init(pac: &Peripherals, apb_speed: u32) {
    init_gpio(pac);
    init_usart(pac, apb_speed);
}

fn init_usart(pac: &Peripherals, apb_speed: u32) {
    pac.USART1.presc().modify(|_, w| w.prescaler().div1());
    // 8 bits
    pac.USART1.cr1().modify(|_, w| {
        w
            .m0().clear_bit()
            .m1().clear_bit()
            .fifoen().enabled()
    });
    pac.USART1.brr().modify(|_, w| w.brr().set((apb_speed / BAUD_RATE) as u16));
    // 1 stop bit
    pac.USART1.cr2().modify(|_, w| {
        w
            .stop().stop1()
    });
    // 8 bits, transmit enabled
    pac.USART1.cr1().modify(|_, w| {
        w
            .te().set_bit()
            .re().set_bit()
            .ue().set_bit()
    });
}

fn init_gpio(pac: &Peripherals) {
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
    pac.GPIOB.pupdr().modify(|_, w| w.pupdr6().pull_down());
}

pub fn flush_rx(pac: &Peripherals) {
    while try_read_byte(pac).is_some() {}
}

pub fn try_write_byte(pac: &Peripherals, byte: u8) -> bool {
    if pac.USART1.isr().read().txe().is_full() {
        false
    } else {
        pac.USART1.tdr().write(|w| w.tdr().set(byte as u16));
        true
    }
}

pub fn write_byte(pac: &Peripherals, byte: u8) {
    while !try_write_byte(pac, byte) {}
}

pub fn try_read_byte(pac: &Peripherals) -> Option<u8> {
    if pac.USART1.isr().read().rxne().is_data_ready() {
        Some(pac.USART1.rdr().read().rdr().bits() as u8)
    } else {
        None
    }
}
