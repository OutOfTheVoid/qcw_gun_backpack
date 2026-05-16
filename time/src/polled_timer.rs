use stm32g4::stm32g474::Peripherals;

pub struct PolledTimer {
    t_start: u64,
    period: u64,
}

impl PolledTimer {
    pub fn new(period_us: u64, pac: &Peripherals) -> Self {
        Self {
            t_start: crate::time_us(pac),
            period: period_us
        }
    }

    pub fn check(&self, pac: &Peripherals) -> bool {
        let t_now = crate::time_us(pac);
        self.period <= (t_now - self.t_start)
    }

    pub fn check_and_read(&self, pac: &Peripherals) -> (bool, u64) {
        let t_now = crate::time_us(pac);
        let t = t_now - self.t_start;
        (self.period <= t, t)
    }

    pub fn check_and_read_and_reset(&mut self, pac: &Peripherals) -> (bool, u64) {
        let t_now = crate::time_us(pac);
        let t = t_now - self.t_start;
        if self.period <= t {
            self.t_start = t_now;
            (true, t)
        } else {
            (false, t)
        }
    }

    pub fn check_and_reset(&mut self, pac: &Peripherals) -> bool {
        let t_now = crate::time_us(pac);
        if self.period <= (t_now - self.t_start) {
            self.t_start = t_now;
            true
        } else {
            false
        }
    }

    pub fn read(&self, pac: &Peripherals) -> u64 {
        crate::time_us(pac) - self.t_start
    }

    pub fn check_and_roll_over(&mut self, pac: &Peripherals) -> bool {
        let t_now = crate::time_us(pac);
        if self.period <= (t_now - self.t_start) {
            self.t_start += self.period;
            true
        } else {
            false
        }
    }

    pub fn check_and_roll_over_with_period(&mut self, pac: &Peripherals, period_us: u64) -> bool {
        let t_now = crate::time_us(pac);
        if self.period <= (t_now - self.t_start) {
            self.t_start += self.period;
            self.period = period_us;
            true
        } else {
            false
        }
    }

    pub fn check_and_roll_over_with_period_and_read(&mut self, pac: &Peripherals, period_us: u64) -> (bool, u64) {
        let t_now = crate::time_us(pac);
        let t = t_now - self.t_start;
        if self.period <= t {
            self.t_start += self.period;
            self.period = period_us;
            (true, t)
        } else {
            (false, t)
        }
    }

    pub fn reset(&mut self, pac: &Peripherals) {
        self.t_start = crate::time_us(pac);
    }

    pub fn reset_with_period(&mut self, pac: &Peripherals, period_us: u64) {
        self.t_start = crate::time_us(pac);
        self.period = period_us;
    }
}
