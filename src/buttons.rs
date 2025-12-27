#![allow(clippy::unwrap_used)]

use embedded_hal::digital::v2::InputPin;
use nrf52840_hal::gpio::{Input, PullUp, Pin};

pub struct Buttons {
    a: Pin<Input<PullUp>>,
    b: Pin<Input<PullUp>>,
    last_a: bool,
    last_b: bool,
}

impl Buttons {
    pub fn new(a: Pin<Input<PullUp>>, b: Pin<Input<PullUp>>) -> Self {
        Self {
            a,
            b,
            last_a: false,
            last_b: false,
        }
    }

    fn read_a(&self) -> bool {
        self.a.is_low().unwrap_or(false)
    }

    fn read_b(&self) -> bool {
        self.b.is_low().unwrap_or(false)
    }

    pub fn pressed_a(&mut self) -> bool {
        let now = self.read_a();
        let edge = now && !self.last_a;
        self.last_a = now;
        edge
    }

    pub fn pressed_b(&mut self) -> bool {
        let now = self.read_b();
        let edge = now && !self.last_b;
        self.last_b = now;
        edge
    }
}
