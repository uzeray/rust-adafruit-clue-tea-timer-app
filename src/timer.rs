#![allow(clippy::unwrap_used)]

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum TimerMode {
    Setting,
    Running,
    Paused,
    Alarm,
}

pub struct TeaTimer {
    max_minutes: u8,
    set_minutes: u8,
    remaining_ms: u32,
    mode: TimerMode,
    alarm_ms: u32,
}

impl TeaTimer {
    pub fn new(max_minutes: u8) -> Self {
        let max = if max_minutes == 0 { 1 } else { max_minutes };
        let mut t = Self {
            max_minutes: max,
            set_minutes: 1,
            remaining_ms: 0,
            mode: TimerMode::Setting,
            alarm_ms: 0,
        };
        t.reload_from_setting();
        t
    }

    pub fn mode(&self) -> TimerMode {
        self.mode
    }

    pub fn setting_minutes(&self) -> u8 {
        self.set_minutes
    }

    pub fn remaining_minutes_seconds(&self) -> (u32, u32) {
        let total_s = self.remaining_ms / 1000;
        let m = total_s / 60;
        let s = total_s % 60;
        (m, s)
    }

    pub fn is_alarm(&self) -> bool {
        self.mode == TimerMode::Alarm
    }

    pub fn alarm_phase(&self, period_ms: u32) -> bool {
        if self.mode != TimerMode::Alarm || period_ms == 0 {
            return false;
        }
        ((self.alarm_ms / period_ms) % 2) == 0
    }

    pub fn inc_minutes(&mut self) {
        if self.mode == TimerMode::Running || self.mode == TimerMode::Alarm {
            return;
        }
        if self.set_minutes < self.max_minutes {
            self.set_minutes = self.set_minutes.saturating_add(1);
        }
        self.reload_from_setting();
        self.mode = TimerMode::Setting;
    }

    pub fn toggle_start_stop(&mut self) {
        match self.mode {
            TimerMode::Setting | TimerMode::Paused => self.mode = TimerMode::Running,
            TimerMode::Running => self.mode = TimerMode::Paused,
            TimerMode::Alarm => {}
        }
    }

    pub fn acknowledge_alarm(&mut self) {
        if self.mode == TimerMode::Alarm {
            self.mode = TimerMode::Setting;
            self.alarm_ms = 0;
            self.reload_from_setting();
        }
    }

    pub fn tick(&mut self, delta_ms: u32) {
        match self.mode {
            TimerMode::Running => {
                if self.remaining_ms > delta_ms {
                    self.remaining_ms -= delta_ms;
                } else {
                    self.remaining_ms = 0;
                    self.mode = TimerMode::Alarm;
                    self.alarm_ms = 0;
                }
            }
            TimerMode::Alarm => {
                self.alarm_ms = self.alarm_ms.wrapping_add(delta_ms);
            }
            TimerMode::Setting | TimerMode::Paused => {}
        }
    }

    fn reload_from_setting(&mut self) {
        self.remaining_ms = (self.set_minutes as u32) * 60_000;
    }
}
