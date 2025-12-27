#![allow(clippy::unwrap_used)]

use core::fmt::Write;

use display_interface_spi::SPIInterfaceNoCS;
use embedded_graphics::{
    mono_font::{ascii::{FONT_10X20, FONT_6X10}, MonoTextStyle},
    pixelcolor::Rgb565,
    prelude::*,
        primitives::{Circle, PrimitiveStyle, PrimitiveStyleBuilder, Rectangle, Triangle},
    text::{Alignment, Text},
};
use embedded_hal::blocking::delay::{DelayMs, DelayUs};
use embedded_hal::digital::v2::OutputPin;
use nrf52840_hal::{
    gpio::{Output, Pin, PushPull},
    pac::TIMER0,
    spim::Spim,
    timer::Timer,
};
use st7789::{Orientation, ST7789};

pub struct MsDelay<T>(pub T);

impl<T> DelayMs<u32> for MsDelay<T>
where
    T: DelayMs<u32>,
{
    fn delay_ms(&mut self, ms: u32) {
        self.0.delay_ms(ms);
    }
}

impl<T> DelayUs<u32> for MsDelay<T>
where
    T: DelayUs<u32>,
{
    fn delay_us(&mut self, us: u32) {
        self.0.delay_us(us);
    }
}

pub fn init_display(
    spi: Spim<nrf52840_hal::pac::SPIM0>,
    dc: Pin<Output<PushPull>>,
    rst: Pin<Output<PushPull>>,
    mut bl: Pin<Output<PushPull>>,
    timer: Timer<TIMER0>,
) -> ST7789<
    SPIInterfaceNoCS<Spim<nrf52840_hal::pac::SPIM0>, Pin<Output<PushPull>>>,
    Pin<Output<PushPull>>,
> {
    let _ = bl.set_high();

    let di = SPIInterfaceNoCS::new(spi, dc);
    let mut delay = MsDelay(timer);

    let mut display = ST7789::new(di, rst, 240, 240);
    display.init(&mut delay).unwrap();
    display.set_orientation(Orientation::Portrait).unwrap();

    clear_full(&mut display, Rgb565::BLACK);

    display
}

pub fn draw_setting<D>(display: &mut D, minutes: u8)
where
    D: DrawTarget<Color = Rgb565>,
{
    clear_full(display, Rgb565::BLACK);

    let title = MonoTextStyle::new(&FONT_10X20, Rgb565::WHITE);
    let small = MonoTextStyle::new(&FONT_6X10, Rgb565::WHITE);

    let mut buf = heapless::String::<16>::new();
    let _ = write!(&mut buf, "{:02} MIN", minutes);

    let _ = Text::with_alignment("TEA TIMER", Point::new(120, 40), title, Alignment::Center)
        .draw(display);

    let _ = Text::with_alignment("SET", Point::new(120, 90), title, Alignment::Center)
        .draw(display);

    let _ = Text::with_alignment(&buf, Point::new(120, 140), title, Alignment::Center)
        .draw(display);

    let _ = Text::with_alignment("A: START/STOP", Point::new(120, 200), small, Alignment::Center)
        .draw(display);

    let _ = Text::with_alignment("B: +1 MIN", Point::new(120, 215), small, Alignment::Center)
        .draw(display);
}

pub fn draw_countdown<D>(display: &mut D, running: bool, minutes: u32, seconds: u32)
where
    D: DrawTarget<Color = Rgb565>,
{
    clear_full(display, Rgb565::BLACK);

    let title = MonoTextStyle::new(&FONT_10X20, Rgb565::WHITE);
    let small = MonoTextStyle::new(&FONT_6X10, Rgb565::WHITE);

    let status = if running { "RUNNING" } else { "PAUSED" };

    let mut buf = heapless::String::<16>::new();
    let _ = write!(&mut buf, "{:02}:{:02}", minutes, seconds);

    let _ = Text::with_alignment("TEA TIMER", Point::new(120, 40), title, Alignment::Center)
        .draw(display);

    let _ = Text::with_alignment(status, Point::new(120, 80), title, Alignment::Center)
        .draw(display);

    let _ = Text::with_alignment(&buf, Point::new(120, 140), title, Alignment::Center)
        .draw(display);

    let _ = Text::with_alignment("A: START/STOP", Point::new(120, 210), small, Alignment::Center)
        .draw(display);
}

pub fn draw_alarm<D>(display: &mut D, phase_on: bool)
where
    D: DrawTarget<Color = Rgb565>,
{
    let bg = if phase_on { Rgb565::RED } else { Rgb565::BLACK };
    let fg = if phase_on { Rgb565::WHITE } else { Rgb565::RED };

    clear_full(display, bg);

    let border = PrimitiveStyleBuilder::new()
        .stroke_color(fg)
        .stroke_width(3)
        .build();

    let ring = PrimitiveStyleBuilder::new()
        .stroke_color(fg)
        .stroke_width(2)
        .build();

    let fill = PrimitiveStyle::with_fill(fg);

    let _ = Rectangle::new(Point::new(6, 6), Size::new(228, 228))
        .into_styled(border)
        .draw(display);

    let c = Point::new(120, 120);

    let _ = Circle::new(Point::new(c.x - 80, c.y - 80), 160)
        .into_styled(ring)
        .draw(display);

    let _ = Circle::new(Point::new(c.x - 60, c.y - 60), 120)
        .into_styled(ring)
        .draw(display);

    let _ = Circle::new(Point::new(c.x - 40, c.y - 40), 80)
        .into_styled(ring)
        .draw(display);

    let _ = Triangle::new(
        Point::new(120, 60),
        Point::new(60, 170),
        Point::new(180, 170),
    )
    .into_styled(border)
    .draw(display);

    let _ = Rectangle::new(Point::new(116, 88), Size::new(8, 52))
        .into_styled(fill)
        .draw(display);

    let _ = Circle::new(Point::new(114, 148), 12)
        .into_styled(fill)
        .draw(display);

    let title = MonoTextStyle::new(&FONT_10X20, fg);
    let small = MonoTextStyle::new(&FONT_6X10, fg);

    let _ = Text::with_alignment("TIME UP", Point::new(120, 26), title, Alignment::Center)
        .draw(display);

    let _ = Text::with_alignment("B: STOP ALARM", Point::new(120, 222), small, Alignment::Center)
        .draw(display);
}


fn clear_full<D>(display: &mut D, color: Rgb565)
where
    D: DrawTarget<Color = Rgb565>,
{
    let _ = Rectangle::new(Point::new(0, 0), Size::new(240, 240))
        .into_styled(PrimitiveStyle::with_fill(color))
        .draw(display);
}
