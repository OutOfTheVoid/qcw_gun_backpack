/*
PA9 - USART1_TX
PB9 - USART3_TX
*/

use stm32g4::stm32g474::Peripherals;

const BAUD_RATE: u32 = 9600;

pub struct Framebuffer {
    buffer: [[u8; 20]; 4]
}

impl Framebuffer {
    pub fn new() -> Self {
        Self {
            buffer: [[' ' as u8; 20]; 4]
        }
    }

    pub fn clear(&mut self, c: char) {
        for buffer in &mut self.buffer[..] {
            buffer.fill(c as u8);
        }
    }

    pub fn set_char(&mut self, x: usize, y: usize, c: char) {
        if x < 20 && y < 4 {
            self.buffer[y][x] = c as u8;
        }
    }

    pub fn write_string(&mut self, x: usize, y: usize, s: &str) {
        for (i, c) in s.chars().enumerate() {
            self.set_char(x + i, y, c);
        }
    }
}

const CLEAR_BYTE: u8 = 0x12;

pub fn init(pac: &Peripherals, apb_speed: u32) {
    init_gpio(pac);
    init_usart(pac, apb_speed);
    reset(pac);
}

pub fn reset(pac: &Peripherals) {
    write_byte_a(pac, CLEAR_BYTE);
    write_byte_b(pac, CLEAR_BYTE);
}

fn init_usart(pac: &Peripherals, apb_speed: u32) {
    pac.USART1.presc().modify(|_, w| w.prescaler().div256());
    pac.USART3.presc().modify(|_, w| w.prescaler().div256());
    // 8 bits
    pac.USART1.cr1().modify(|_, w| {
        w
            .m0().clear_bit()
            .m1().clear_bit()
            .fifoen().enabled()
    });
    pac.USART3.cr1().modify(|_, w| {
        w
            .m0().clear_bit()
            .m1().clear_bit()
            .fifoen().enabled()
    });
    pac.USART1.brr().modify(|_, w| w.brr().set((apb_speed / 256 / BAUD_RATE) as u16));
    pac.USART3.brr().modify(|_, w| w.brr().set((apb_speed / 256 / BAUD_RATE) as u16));
    // 1 stop bit, tx inverted
    pac.USART1.cr2().modify(|_, w| {
        w
            .stop().stop1()
            .txinv().inverted()
    });
    pac.USART3.cr2().modify(|_, w| {
        w
            .stop().stop1()
            .txinv().inverted()
    });
    // 8 bits, transmit enabled
    pac.USART1.cr1().modify(|_, w| {
        w
            .te().set_bit()
            .ue().set_bit()
    });
    pac.USART3.cr1().modify(|_, w| {
        w
            .te().set_bit()
            .ue().set_bit()
    });
}

fn init_gpio(pac: &Peripherals) {
    pac.GPIOA.afrh().modify(|_, w| w.afrh9().af7());
    pac.GPIOB.afrh().modify(|_, w| w.afrh9().af7());
    pac.GPIOA.moder().modify(|_, w| w.moder9().alternate());
    pac.GPIOB.moder().modify(|_, w| w.moder9().alternate());
    pac.GPIOA.otyper().modify(|_, w| w.ot9().push_pull());
    pac.GPIOB.otyper().modify(|_, w| w.ot9().push_pull());
    pac.GPIOA.ospeedr().modify(|_, w| w.ospeedr9().medium_speed());
    pac.GPIOB.ospeedr().modify(|_, w| w.ospeedr9().medium_speed());
}

fn try_write_byte_a(pac: &Peripherals, byte: u8) -> bool {
    if pac.USART1.isr().read().txe().is_full() {
        false
    } else {
        pac.USART1.tdr().write(|w| w.tdr().set(byte as u16));
        true
    }
}

fn try_write_byte_b(pac: &Peripherals, byte: u8) -> bool {
    if pac.USART3.isr().read().txe().is_full() {
        false
    } else {
        pac.USART3.tdr().write(|w| w.tdr().set(byte as u16));
        true
    }
}

fn write_byte_a(pac: &Peripherals, byte: u8) {
    while !try_write_byte_a(pac, byte) {}
}

fn write_byte_b(pac: &Peripherals, byte: u8) {
    while !try_write_byte_b(pac, byte) {}
}

pub fn present(pac: &Peripherals, fb: &Framebuffer) {
    for y in 0..2 {
        for x in 0..20 {
            write_byte_a(pac, fb.buffer[0 + y][x]);
            write_byte_b(pac, fb.buffer[2 + y][x]);
            time::delay_us(pac, 2);
        }
    }
}
