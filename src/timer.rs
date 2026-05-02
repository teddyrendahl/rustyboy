pub struct Timer {
    pub internal_counter: u16,
    pub tima: u8,
    pub tma: u8,
    pub tac: u8,
    overflow_pending: bool,
    overflow_cycles: u8,
}

impl Timer {
    pub fn step(&mut self, cycles: u8) -> bool {
        if self.overflow_pending {
            self.overflow_cycles = self.overflow_cycles.saturating_sub(cycles);
            if self.overflow_cycles == 0 {
                self.tima = self.tma;
                self.overflow_pending = false;
                return true;
            }
        }
        for _ in 0..cycles {
            self.incr();
        }
        false
    }

    pub fn write_div(&mut self) {
        if self.sample() && self.enabled() {
            self.increment_tima();
        }
        self.internal_counter = 0;
    }

    pub fn write_tima(&mut self, val: u8) {
        self.tima = val;
        self.overflow_pending = false;
        self.overflow_cycles = 0;
    }

    fn increment_tima(&mut self) {
        self.tima = self.tima.wrapping_add(1);
        if self.tima == 0 {
            self.overflow_pending = true;
            self.overflow_cycles = 4;
        }
    }

    fn enabled(&self) -> bool {
        self.tac & 0x04 != 0
    }

    fn sample(&self) -> bool {
        let bit = match self.tac & 0x03 {
            0 => 9,
            1 => 3,
            2 => 5,
            3 => 7,
            _ => unreachable!(),
        };
        (self.internal_counter >> bit) & 1 == 1
    }

    fn incr(&mut self) {
        let prior = self.sample();
        self.internal_counter = self.internal_counter.wrapping_add(1);
        let post = self.sample();
        if prior && !post && self.enabled() {
            self.increment_tima();
        }
    }

    pub fn new() -> Self {
        Timer {
            internal_counter: 0,
            tima: 0,
            tma: 0,
            tac: 0,
            overflow_pending: false,
            overflow_cycles: 0,
        }
    }
}
