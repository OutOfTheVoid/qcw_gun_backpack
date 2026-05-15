use stm32g4::stm32g474::Peripherals;
use time::time_us;

pub struct Trigger {
    last_state: Option<bool>,
    last_time: u64,
}

const FIRE_COOLDOWN: u64 = 100_000;

impl Trigger {
    pub fn new(pac: &Peripherals) -> Self {
        pac.GPIOA.moder().modify(|_, w| w.moder15().input());
        pac.GPIOA.moder().modify(|_, w| w.moder11().input());
        pac.GPIOA.pupdr().modify(|_, w| w.pupdr15().pull_down());
        pac.GPIOA.pupdr().modify(|_, w| w.pupdr11().pull_down());
        Self {
            last_state: None,
            last_time: time_us(pac),
        }
    }

    pub fn check(&mut self, pac: &Peripherals) -> bool {
        let a = pac.GPIOA.idr().read().idr11().bit_is_set();
        let b = pac.GPIOA.idr().read().idr15().bit_is_set();

        let trigger_state = a & !b;
        let untrigger_state = !a & b;
        let fire_signal = trigger_state && self.last_state == Some(false);
        self.last_state = match (trigger_state, untrigger_state, self.last_state) {
            (true, false, _) => Some(true),
            (false, true, _) => Some(false),
            (_, _, state) => state
        };

        let t_now = time::time_us(pac);
        let dt_last_fire = t_now - self.last_time;

        if fire_signal && dt_last_fire >= FIRE_COOLDOWN {
            self.last_time = t_now;
            true
        } else {
            false
        }
    }

    pub fn on_cooldown(&self, pac: &Peripherals) -> bool {
        let t_now = time::time_us(pac);
        let dt_last_fire = t_now - self.last_time;
        dt_last_fire < FIRE_COOLDOWN
    }
}
