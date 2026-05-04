#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32g4::stm32g474 as pac;

mod init;

use init::*;

use tc_com::{TcCom, Message};

const KEEPALIVE_INTERVAL_US: u64 = 1000;

#[entry]
unsafe fn main() -> ! {
    let pac = pac::Peripherals::steal();
    system_init(&pac);

    let mut com = TcCom::new(&pac);

    // wait 1000 ms for startup
    time::delay_us(&pac, 1_000_000);
    // send startup message
    com.send(&pac, Message::Startup);

    let mut t_last_keepalive = time::time_us(&pac);

    loop {
        let t_now = time::time_us(&pac);
        let dt_keepalive = t_now - t_last_keepalive;
        if dt_keepalive >= KEEPALIVE_INTERVAL_US {
            t_last_keepalive = t_now;
            com.send(&pac, Message::KeepAlive);
        }
    }
}
