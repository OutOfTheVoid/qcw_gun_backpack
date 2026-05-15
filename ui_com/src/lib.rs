#![no_std]
#![no_main]
use stm32g4::stm32g474::Peripherals;

mod usart;

pub enum Message {
    // 0b0100_0000 vlow, vhigh
    ReportChargeVoltage(u32),
    // 0b1000_0000 vlow, vhigh
    CommandChargeVoltage(u32),
    // 0b1000_0001 tlow, thigh
    CommandRampTime(u32),
    // 0b1000_0010 pct
    CommandRampAmpPct(u8),
    // 0b1000_0011 tlow, thigh
    CommandStarburstTime(u32),
    // 0b1000_0100 pct
    CommandStarburstPct(u8),
    // 0b1000_0101 cnt
    CommandBurstCount(u8),
    // 0b1000_0110 tlow, thigh
    CommandBreakTime(u32),
    // something invalid
    Error,
}

const MAX_MESSAGE_LENGTH: usize = 4;
const FRAMING_BYTES: usize = 2;

pub struct UiCom {
    rx_buffer: [u8; MAX_MESSAGE_LENGTH],
    rx_count: usize
}

impl UiCom {
    pub fn new(pac: &Peripherals, apb_speed: u32) -> Self {
        usart::init(pac, apb_speed);
        usart::flush_rx(pac);
        time::delay_us(pac, 100_000);
        Self {
            rx_buffer: [0u8; MAX_MESSAGE_LENGTH],
            rx_count: 0,
        }
    }

    pub fn check(&mut self, pac: &Peripherals) -> Option<Message> {
        while self.rx_count == 0 {
            if let Some(byte) = usart::try_read_byte(pac) {
                if byte != 0 {
                    self.rx_buffer[0] = byte;
                    self.rx_count = 1;
                }
            } else {
                return None;
            }
        }
        let expected_length = match self.rx_buffer[0] {
            0b0100_0000 |
            0b1000_0000 |
            0b1000_0001 |
            0b1000_0011 |
            0b1000_0110 => 3,
            0b1000_0010 |
            0b1000_0100 |
            0b1000_0101 => 2,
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
            0b0100_0000 => {
                let voltage = (self.rx_buffer[1] as u32) | ((self.rx_buffer[2] as u32) << 8);
                self.rx_count = 0;
                Some(Message::ReportChargeVoltage(voltage))
            },
            0b1000_0000 => {
                let voltage = (self.rx_buffer[1] as u32) | ((self.rx_buffer[2] as u32) << 8);
                self.rx_count = 0;
                Some(Message::CommandChargeVoltage(voltage))
            },
            0b1000_0001 => {
                let time = (self.rx_buffer[1] as u32) | ((self.rx_buffer[2] as u32) << 8);
                self.rx_count = 0;
                Some(Message::CommandRampTime(time))
            },
            0b1000_0010 => {
                let pct = self.rx_buffer[1];
                self.rx_count = 0;
                Some(Message::CommandRampAmpPct(pct))
            },
            0b1000_0011 => {
                let time = (self.rx_buffer[1] as u32) | ((self.rx_buffer[2] as u32) << 8);
                self.rx_count = 0;
                Some(Message::CommandStarburstTime(time))
            },
            0b1000_0100 => {
                let pct = self.rx_buffer[1];
                self.rx_count = 0;
                Some(Message::CommandStarburstPct(pct))
            },
            0b1000_0101 => {
                let count = self.rx_buffer[1];
                self.rx_count = 0;
                Some(Message::CommandBurstCount(count))
            },
            0b1000_0110 => {
                let time = (self.rx_buffer[1] as u32) | ((self.rx_buffer[2] as u32) << 8);
                self.rx_count = 0;
                Some(Message::CommandBreakTime(time))
            }
            _ => {
                self.rx_count = 0;
                Some(Message::Error)
            }
        }
    }

    pub fn send(&mut self, pac: &Peripherals, message: Message) {
        let mut tx_buffer = [0u8; MAX_MESSAGE_LENGTH];
        let count = match message {
            Message::ReportChargeVoltage(voltage) => {
                tx_buffer[0] = 0b0100_0000;
                tx_buffer[1] = voltage as u8;
                tx_buffer[2] = (voltage >> 8) as u8;
                3
            },
            Message::CommandChargeVoltage(voltage) => {
                tx_buffer[0] = 0b1000_0000;
                tx_buffer[1] = voltage as u8;
                tx_buffer[2] = (voltage >> 8) as u8;
                3
            },
            Message::CommandRampTime(time) => {
                tx_buffer[0] = 0b1000_0001;
                tx_buffer[1] = time as u8;
                tx_buffer[2] = (time >> 8) as u8;
                3
            },
            Message::CommandRampAmpPct(pct) => {
                tx_buffer[0] = 0b1000_0010;
                tx_buffer[1] = pct;
                2
            },
            Message::CommandStarburstTime(time) => {
                tx_buffer[0] = 0b1000_0011;
                tx_buffer[1] = time as u8;
                tx_buffer[2] = (time >> 8) as u8;
                3
            },
            Message::CommandStarburstPct(pct) => {
                tx_buffer[0] = 0b1000_0100;
                tx_buffer[1] = pct;
                2
            },

            Message::CommandBurstCount(pct) => {
                tx_buffer[0] = 0b1000_0101;
                tx_buffer[1] = pct;
                2
            },

            Message::CommandBreakTime(time) => {
                tx_buffer[0] = 0b1000_0110;
                tx_buffer[1] = time as u8;
                tx_buffer[2] = (time >> 8) as u8;
                3
            },

            Message::Error => {
                tx_buffer[0] = 0xFF;
                1
            }
        };
        for _ in 0..FRAMING_BYTES {
            usart::write_byte(pac, 0);
        }
        for i in 0..count {
            usart::write_byte(pac, tx_buffer[i]);
        }
    }
}


