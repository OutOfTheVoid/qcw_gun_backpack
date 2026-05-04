use stm32g4::stm32g474::Peripherals;

/*
PA0 - ADC12_IN1 - battery voltage monitor
PA1 - ADC12_IN2 - charge voltage monitor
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
    
}

