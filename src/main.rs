#![no_std]
#![no_main]
#![allow(clippy::unwrap_used)]

use cortex_m::peripheral::syst::SystClkSource;
use cortex_m::Peripherals as CorePeripherals;
use cortex_m_rt::entry;
use nrf52840_hal as hal;
use panic_halt as _;

use hal::{
    gpio::{p0::Parts as P0Parts, p1::Parts as P1Parts, Input, Level, Output, Pin, PullUp, PushPull},
    pac,
    prelude::*,
    spim::{Frequency, Pins as SpimPins, Spim, MODE_3},
    timer::Timer,
};

mod buttons;
mod display;
mod timer;

use buttons::Buttons;
use display::{draw_alarm, draw_countdown, draw_setting, init_display};
use timer::{TeaTimer, TimerMode};

fn delay_ms(cp: &mut CorePeripherals, ms: u32) {
    for _ in 0..ms {
        while !cp.SYST.has_wrapped() {}
    }
}

#[entry]
fn main() -> ! {
    let mut cp = CorePeripherals::take().unwrap();
    let p = pac::Peripherals::take().unwrap();

    cp.SYST.set_clock_source(SystClkSource::Core);
    cp.SYST.set_reload(64_000 - 1);
    cp.SYST.clear_current();
    cp.SYST.enable_counter();

    let port0 = P0Parts::new(p.P0);
    let port1 = P1Parts::new(p.P1);

    let mut led: Pin<Output<PushPull>> = port1
        .p1_01
        .into_push_pull_output(Level::Low)
        .degrade();

    let btn_a: Pin<Input<PullUp>> = port1.p1_02.into_pullup_input().degrade();
    let btn_b: Pin<Input<PullUp>> = port1.p1_10.into_pullup_input().degrade();

    let mut buttons = Buttons::new(btn_a, btn_b);

    let sck = port0.p0_14.into_push_pull_output(Level::Low).degrade();
    let mosi = port0.p0_15.into_push_pull_output(Level::Low).degrade();
    let mut tft_cs = port0.p0_12.into_push_pull_output(Level::Low).degrade();
    let tft_dc = port0.p0_13.into_push_pull_output(Level::Low).degrade();
    let tft_rst = port1.p1_03.into_push_pull_output(Level::Low).degrade();
    let tft_bl = port1.p1_05.into_push_pull_output(Level::Low).degrade();

    tft_cs.set_low().ok();

    let spi_pins = SpimPins {
        sck: Some(sck),
        miso: None,
        mosi: Some(mosi),
    };
    let spi = Spim::new(p.SPIM0, spi_pins, Frequency::M4, MODE_3, 0);

    let timer0 = Timer::new(p.TIMER0);

    let mut display = init_display(spi, tft_dc, tft_rst, tft_bl, timer0);

    let mut tea = TeaTimer::new(30);

    draw_setting(&mut display, tea.setting_minutes());

    let mut last_mode = tea.mode();
    let mut last_set = tea.setting_minutes();
    let mut last_m: u32 = 0;
    let mut last_s: u32 = 0;
    let mut last_phase = false;

    loop {
        if buttons.pressed_a() {
            tea.toggle_start_stop();
        }

        if buttons.pressed_b() {
            if tea.is_alarm() {
                tea.acknowledge_alarm();
            } else {
                tea.inc_minutes();
            }
        }

        tea.tick(10);

        let mode = tea.mode();

        match mode {
            TimerMode::Setting => {
                led.set_low().ok();

                let set = tea.setting_minutes();
                if mode != last_mode || set != last_set {
                    draw_setting(&mut display, set);
                }

                last_set = set;
            }
            TimerMode::Running | TimerMode::Paused => {
                led.set_low().ok();

                let (m, s) = tea.remaining_minutes_seconds();
                let running = mode == TimerMode::Running;

                if mode != last_mode || m != last_m || s != last_s {
                    draw_countdown(&mut display, running, m, s);
                }

                last_m = m;
                last_s = s;
            }
            TimerMode::Alarm => {
                let phase = tea.alarm_phase(250);

                if phase {
                    led.set_high().ok();
                } else {
                    led.set_low().ok();
                }

                if mode != last_mode || phase != last_phase {
                    draw_alarm(&mut display, phase);
                }

                last_phase = phase;
            }
        }

        last_mode = mode;

        delay_ms(&mut cp, 10);
    }
}
