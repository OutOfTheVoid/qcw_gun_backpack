#![no_std]
#![no_main]
use stm32g4::stm32g474::Peripherals;

mod usart;

const MAX_MESSAGE_LENGTH: usize = 4;

pub struct TcCom {
    rx_buffer: [u8; MAX_MESSAGE_LENGTH],
    rx_count: usize,
}

pub enum RampStyle {
    // 0b0000_0000
    Normal,
    // 0b0000_0001
    Starburst,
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

    // 0b0001_0000 <low> <high> 
    SetBuckScale(u16),

    // 0b0001_0001 <low> <high>
    SetRampStartPower(u16),

    // 0b0010_0000 <low> <high>
    SetRampTime(u16),

    // 0b0010_0001 <low> <high>
    SetRampStartupTime(u16),

    // 0b0010_0010 <low> <high>
    SetRampKneeTime(u16),

    // 0b0011_0000 <low> <high>
    ReportChargeVoltage(u32),

    // anything else
    Error,
}

impl TcCom {
    pub fn new(pac: &Peripherals, apb_speed: u32) -> Self {
        usart::init(pac, apb_speed);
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
            0b0001_0000 | 
            0b0001_0001 |
            0b0010_0000 |
            0b0010_0001 |
            0b0010_0010 |
            0b0011_0000 => {
                3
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
            0b0001_0000 => {
                self.rx_count = 0;
                Some(Message::SetBuckScale(self.rx_buffer[1] as u16 | ((self.rx_buffer[2] as u16) << 8)))
            },
            0b0001_0001 => {
                self.rx_count = 0;
                Some(Message::SetRampStartPower(self.rx_buffer[1] as u16 | ((self.rx_buffer[2] as u16) << 8)))
            },
            0b0010_0000 => {
                self.rx_count = 0;
                Some(Message::SetRampTime(self.rx_buffer[1] as u16 | ((self.rx_buffer[2] as u16) << 8)))
            },
            0b0010_0001 => {
                self.rx_count = 0;
                Some(Message::SetRampStartupTime(self.rx_buffer[1] as u16 | ((self.rx_buffer[2] as u16) << 8)))
            },
            0b0010_0010 => {
                self.rx_count = 0;
                Some(Message::SetRampKneeTime(self.rx_buffer[1] as u16 | ((self.rx_buffer[2] as u16) << 8)))
            },
            0b0011_0000 => {
                self.rx_count = 0;
                let unscaled_value = self.rx_buffer[1] as u16 | ((self.rx_buffer[2] as u16) << 8);
                let scaled_voltage = (unscaled_value * 500) / 0xFFFF;
                Some(Message::ReportChargeVoltage(scaled_voltage as u32))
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
            Message::SetBuckScale(scale) => {
                tx_buffer[0] = 0b0001_0000;
                tx_buffer[1] = scale as u8;
                tx_buffer[2] = (scale >> 8) as u8;
                3
            },
            Message::SetRampStartPower(power) => {
                tx_buffer[0] = 0b0001_0001;
                tx_buffer[1] = power as u8;
                tx_buffer[2] = (power >> 8) as u8;
                3
            },
            Message::SetRampTime(time_us) => {
                tx_buffer[0] = 0b0010_0000;
                tx_buffer[1] = time_us as u8;
                tx_buffer[2] = (time_us >> 8) as u8;
                3
            },
            Message::SetRampStartupTime(time_us) => {
                tx_buffer[0] = 0b0010_0000;
                tx_buffer[1] = time_us as u8;
                tx_buffer[2] = (time_us >> 8) as u8;
                3
            },
            Message::SetRampKneeTime(time_us) => {
                tx_buffer[0] = 0b0010_0000;
                tx_buffer[1] = time_us as u8;
                tx_buffer[2] = (time_us >> 8) as u8;
                3
            },
            Message::ReportChargeVoltage(voltage) => {
                tx_buffer[0] = 0b0011_0000;
                let scaled_value = (voltage * 0xFFFF) / 500;
                tx_buffer[1] = scaled_value as u8;
                tx_buffer[2] = (scaled_value >> 8) as u8;
                3
            }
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
