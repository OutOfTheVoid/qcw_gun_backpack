#![no_std]
#![no_main]
use stm32g4::stm32g474::Peripherals;

mod usart;

const MAX_MESSAGE_LENGTH: usize = 4;
const FRAMING_COUNT: usize = 2;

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
    Start,

    // 0b0000_0001 <state>
    DebugLedWrite(bool),

    // 0b0001_0000 <pct> 
    SetRampScale(u8),

    // 0b0001_0001 <pct> 
    SetStarburstScale(u8),

    // 0b0010_0000 <low> <high>
    SetRampTime(u16),

    // 0b0010_0001 <low> <high>
    SetStarburstTime(u16),

    // 0b0010_0011 <vlow> <vhigh>
    SetChargeVoltage(u16),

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

    pub fn handshake(&mut self, pac: &Peripherals, timeout: u64) -> Result<(), ()> {
        usart::flush_rx(pac);
        time::delay_us(pac, timeout / 2);
        let t_start = time::time_us(pac);
        self.send(pac, Message::Startup);
        while (time::time_us(pac) - t_start) < timeout {
            match self.check(pac) {
                Some(Message::Startup) => return Ok(()),
                _ => {}
            }
        }
        Err(())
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
                return Some(Message::Start)
            },
            0b0000_0001 |
            0b0001_0000 |
            0b0001_0001 => 2,
            0b0011_0000 |
            0b0010_0000 |
            0b0010_0001 |
            0b0010_0011 => {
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
                let pct = self.rx_buffer[1];
                Some(Message::SetRampScale(pct))
            },
            0b0001_0001 => {
                self.rx_count = 0;
                let pct = self.rx_buffer[1];
                Some(Message::SetStarburstScale(pct))
            },
            0b0010_0000 => {
                self.rx_count = 0;
                let ramp_time = self.rx_buffer[1] as u16 | ((self.rx_buffer[2] as u16) << 8);
                Some(Message::SetRampTime(ramp_time))
            },
            0b0010_0001 => {
                self.rx_count = 0;
                let starburst_time = self.rx_buffer[1] as u16 | ((self.rx_buffer[2] as u16) << 8);
                Some(Message::SetStarburstTime(starburst_time))
            },
            0b0010_0011 => {
                self.rx_count = 0;
                let voltage = self.rx_buffer[1] as u16 | ((self.rx_buffer[2] as u16) << 8);
                Some(Message::SetChargeVoltage(voltage))
            },
            0b0011_0000 => {
                self.rx_count = 0;
                let voltage = self.rx_buffer[1] as u16 | ((self.rx_buffer[2] as u16) << 8);
                Some(Message::ReportChargeVoltage(voltage as u32))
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
            Message::SetRampScale(pct) => {
                tx_buffer[0] = 0b0001_0000;
                tx_buffer[1] = pct;
                2
            },
            Message::SetStarburstScale(pct) => {
                tx_buffer[0] = 0b0001_0000;
                tx_buffer[1] = pct;
                2
            },
            Message::SetRampTime(time) => {
                tx_buffer[0] = 0b0010_0000;
                tx_buffer[1] = time as u8;
                tx_buffer[2] = (time >> 8) as u8;
                3
            },
            Message::SetStarburstTime(time) => {
                tx_buffer[0] = 0b0010_0001;
                tx_buffer[1] = time as u8;
                tx_buffer[2] = (time >> 8) as u8;
                3
            },
            Message::SetChargeVoltage(voltage) => {
                tx_buffer[0] = 0b0010_0011;
                tx_buffer[1] = voltage as u8;
                tx_buffer[2] = (voltage >> 8) as u8;
                3
            },
            Message::ReportChargeVoltage(voltage) => {
                tx_buffer[0] = 0b0011_0000;
                tx_buffer[1] = voltage as u8;
                tx_buffer[2] = (voltage >> 8) as u8;
                3
            }
            Message::Start => {
                tx_buffer[0] = 0b1111_0000;
                1
            },
            Message::Error => {
                tx_buffer[0] = 0xFF;
                1
            }
        };
        for _ in 0..FRAMING_COUNT {
            usart::write_byte(pac, 0x00);
        }
        for i in 0..count {
            usart::write_byte(pac, tx_buffer[i]);
        }
    }
}
