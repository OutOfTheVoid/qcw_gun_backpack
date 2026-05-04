#![no_std]
#![no_main]
use stm32g4::stm32g474::Peripherals;

mod usart;

const MAX_MESSAGE_LENGTH: usize = 4;

pub struct TcCom {
    rx_buffer: [u8; MAX_MESSAGE_LENGTH],
    rx_count: usize,
}

pub enum Message {
    // 0b1110_1110
    Startup,
    
    // 0b0110_1001
    KeepAlive,

    // 0b1110_0000
    LowBattery,

    // 0b1111_0000
    Stop,

    // 0b0000_0001 <state>
    DebugLedWrite(bool),

    // anything else
    Error,
}

impl TcCom {
    pub fn new(pac: &Peripherals) -> Self {
        usart::init(pac);
        Self {
            rx_buffer: [0; MAX_MESSAGE_LENGTH],
            rx_count: 0,
        }
    }

    pub fn check(&mut self, pac: &Peripherals) -> Option<Message> {
        if self.rx_count == 0 {
            if let Some(byte) = usart::try_read_byte(pac) {
                self.rx_buffer[0] = byte;
                self.rx_count += 1;
            } else {
                return None;
            }
        }
        let expected_length = match self.rx_buffer[0] {
            0b1110_1110 => {
                self.rx_count = 0;
                return Some(Message::Startup)
            },
            0b0110_1001 => {
                self.rx_count = 0;
                return Some(Message::KeepAlive)
            },
            0b1110_0000 => {
                self.rx_count = 0;
                return Some(Message::LowBattery)
            },
            0b1111_0000 => {
                self.rx_count = 0;
                return Some(Message::Stop)
            },
            0b0000_0001 => {
                2
            },
            _ => {
                self.rx_count = 0;
                return Some(Message::Error)
            }
        };
        while self.rx_count < expected_length {
            if let Some(byte) = usart::try_read_byte(pac) {
                self.rx_buffer[self.rx_count] = byte;
                self.rx_count += 1;
            } else {
                return None
            }
        };
        match self.rx_buffer[0] {
            0b0000_0001 => {
                self.rx_count = 0;
                Some(Message::DebugLedWrite(self.rx_buffer[1] != 0))
            },
            _ => {
                self.rx_count = 0;
                Some(Message::Error)
            }
        }
    }

    pub fn send(&mut self, pac: &Peripherals, message: Message) {
        let mut tx_buffer = [0u8; MAX_MESSAGE_LENGTH];
        let count = match message {
            Message::Startup => {
                tx_buffer[0] = 0b1110_1110;
                1
            },
            Message::KeepAlive => {
                tx_buffer[0] = 0b0110_1001;
                1
            },
            Message::LowBattery => {
                tx_buffer[0] = 0b1110_0000;
                1
            },
            Message::DebugLedWrite(state) => {
                tx_buffer[0] = 0b0000_0001;
                tx_buffer[1] = if state { 0xFF } else { 0 };
                2
            },
            Message::Stop => {
                tx_buffer[0] = 0b1111_0000;
                1
            },
            Message::Error => {
                tx_buffer[0] = 0xFF;
                1
            }
        };
        for i in 0..count {
            usart::write_byte(pac, tx_buffer[i]);
        }
    }
}
