# Adafruit CLUE Tea Timer (Rust + nRF52840 HAL)

A simple countdown “tea timer” application for the **Adafruit CLUE (nRF52840)** written in Rust.

The app:

* Uses the two **front buttons** to start/stop and set minutes
* Shows timer state and remaining time on the built-in **240x240 TFT display**
* Provides a visual **alarm screen** when time is up
* Blinks the **rear status LED** during the alarm

It is implemented using the `nrf52840-hal`, `st7789`, `embedded-graphics`, and `embedded-hal` crates and is split into small modules.

---

## Features

* Countdown timer (minutes + seconds)
* Default setting: **1 minute**
* Maximum: **30 minutes**
* Button A (front) → **Start / Stop** (toggle between Running and Paused)
* Button B (front)

  * In Setting/Paused → **+1 minute** (up to 30)
  * In Alarm → **Stop alarm** and return to Setting
* Alarm behavior (when remaining time reaches `00:00`)

  * Full-screen visual alarm with blinking effect
  * Rear LED blinks while alarm is active

---

## Hardware and Pin Mapping

This project targets the **Adafruit CLUE (nRF52840)** board.

### GPIO usage

* Rear status LED

  * `P1.01` → `Output<PushPull>`

* Front buttons

  * Button A → `P1.02` (`Input<PullUp>`)
  * Button B → `P1.10` (`Input<PullUp>`)
  * Buttons are **active-low** (pressed = `LOW`)

### TFT display (ST7789)

SPI interface is driven by `SPIM0`:

* SPI pins

  * SCK  → `P0.14`
  * MOSI → `P0.15`
  * MISO → not used
  * CS   → `P0.12` (forced **LOW**; handled via `SPIInterfaceNoCS`)
  * Mode → `MODE_3`
  * Frequency → `4 MHz` (`Frequency::M4`)

* Control pins

  * DC   → `P0.13`
  * RST  → `P1.03`
  * BL   → `P1.05` (set HIGH to enable backlight)

---

## Crates

From `Cargo.toml`:

* `cortex-m-rt`, `cortex-m` — Cortex-M runtime and core support
* `panic-halt` — minimal panic handler
* `nrf52840-hal`, `nrf52840-pac` — hardware abstraction and peripheral access
* `embedded-hal` — common I/O and delay traits
* `st7789` — TFT driver
* `display-interface-spi` — SPI + DC bridge for `st7789`
* `embedded-graphics` — UI rendering (text + shapes)
* `heapless` — formatting without allocation

---

## Memory and Target Configuration

Target:

* `thumbv7em-none-eabihf`

`.cargo/config.toml`:

```toml
[build]
target = "thumbv7em-none-eabihf"

[target.thumbv7em-none-eabihf]
rustflags = ["-C", "link-arg=-Tlink.x"]

[env]
UF2_FAMILY = "nrf52840"
```

`memory.x` places firmware **after** the UF2 bootloader:

```ld
MEMORY
{
  FLASH : ORIGIN = 0x00026000, LENGTH = 0x0DA000
  RAM   : ORIGIN = 0x20000000, LENGTH = 256K
}
```

---

## Module Overview

### `main.rs`

* Initializes GPIO, SPI (`SPIM0`), TFT display, and a SysTick-based 10 ms loop
* Reads A/B button edges via `Buttons`
* Drives state machine via `TeaTimer`
* Updates UI only when state or displayed values change
* Blinks LED during Alarm state

### `buttons.rs`

* Edge detection for active-low buttons
* `pressed_a()` and `pressed_b()` return `true` only on a new press

### `timer.rs`

* Countdown timer state machine:

  * `Setting`, `Running`, `Paused`, `Alarm`
* Implements minute setting, start/stop toggle, ticking, and alarm acknowledgment

### `display.rs`

* Initializes ST7789 and provides drawing functions:

  * Setting screen
  * Running/Paused countdown screen
  * Alarm screen (shapes + blink)

---

## Building and Flashing

### 1) Build (release)

```bash
cargo build --release
```

### 2) Create `clue-tea-timer.bin`

```bash
cargo objcopy --release -- -O binary clue-tea-timer.bin
```

### 3) Convert to UF2 (base 0x26000, nRF52840 family)

Using `uf2conv.py`:

```bash
python uf2conv.py clue-tea-timer.bin -c -b 0x00026000 -f 0xADA52840 -o clue-tea-timer.uf2
```

### 4) Flash to CLUE

1. Double-tap **RESET** to enter UF2 bootloader mode (drive appears, e.g. `F:`).
2. Copy `clue-tea-timer.uf2` onto the drive.
3. The board reboots and runs the tea timer.

---

## How to Use

* On boot: **Setting** mode shows `01 MIN`
* Press **B** to increase minutes (up to **30**)
* Press **A** to start; press **A** again to pause
* When time reaches zero, **Alarm** screen appears and the LED blinks
* Press **B** to stop the alarm and return to Setting

---

## Author

Ünal Zeray
