//! # GPIO 'Blinky' Example
//!
//! This application demonstrates how to control a GPIO pin on the RP2040.
//!
//! It may need to be adapted to your particular board layout and/or pin assignment.
//!
//! See the `Cargo.toml` file for Copyright and license details.

#![no_std]
#![no_main]
extern crate embedded_hal;
extern crate fugit;
extern crate panic_halt;
extern crate rp2040_hal;

// Ensure we halt the program on panic (if we don't mention this crate it won't
// be linked)
use panic_halt as _;

// Alias for our HAL crate
use rp2040_hal::{self as hal, I2C};

// A shorter alias for the Peripheral Access Crate, which provides low-level
// register access
use hal::pac;

// Some traits we need
use embedded_hal::blocking::i2c::Write;
use embedded_hal::digital::v2::OutputPin;
use rp2040_hal::clocks::Clock;

use fugit::RateExtU32;

/// The linker will place this boot block at the start of our program image. We
/// need this to help the ROM bootloader get our code up and running.
/// Note: This boot block is not necessary when using a rp-hal based BSP
/// as the BSPs already perform this step.
#[link_section = ".boot2"]
#[used]
pub static BOOT2: [u8; 256] = rp2040_boot2::BOOT_LOADER_GENERIC_03H;

/// External high-speed crystal on the Raspberry Pi Pico board is 12 MHz. Adjust
/// if your board has a different frequency
const XTAL_FREQ_HZ: u32 = 12_000_000u32;

pub struct Lcd<I> {
    pub i2c: I,
}

impl<I2C> Lcd<I2C>
where
    I2C: Write,
{
    const LCD_ADDR: u8 = 0x3F;
    const BACKLIGHT: u8 = 0x08;
    const ENABLE: u8 = 0x04;
    const READ_WRITE: u8 = 0x02; // 0 for write
    const REGISTER_SELECT: u8 = 0x01;

    pub fn init(&mut self, delay: &mut cortex_m::delay::Delay) -> Result<(), I2C::Error> {
        delay.delay_ms(50);

        // Initialize in 4-bit mode
        self.write_nibble(0x30, delay)?;
        delay.delay_ms(5);
        self.write_nibble(0x30, delay)?;
        delay.delay_ms(1);
        self.write_nibble(0x30, delay)?;
        delay.delay_ms(1);
        self.write_nibble(0x20, delay)?; // Switch to 4-bit

        // Configure LCD
        self.write_command(0x28, delay)?; // 4-bit, 2 lines, 5x8
        self.write_command(0x0C, delay)?; // Display on, cursor off
        self.write_command(0x06, delay)?; // Entry mode increment
        self.write_command(0x01, delay)?; // Clear display
        delay.delay_ms(2);

        Ok(())
    }

    pub fn write_nibble(
        &mut self,
        nibble: u8,
        delay: &mut cortex_m::delay::Delay,
    ) -> Result<(), I2C::Error> {
        let data = nibble | Self::BACKLIGHT;

        self.i2c.write(Self::LCD_ADDR, &[data | Self::ENABLE])?;
        delay.delay_us(1);

        self.i2c.write(Self::LCD_ADDR, &[data & !Self::ENABLE])?;
        delay.delay_us(50);

        Ok(())
    }

    pub fn write_command(
        &mut self,
        cmd: u8,
        delay: &mut cortex_m::delay::Delay,
    ) -> Result<(), I2C::Error> {
        self.write_nibble((cmd & 0xF0) | 0x00, delay)?;

        self.write_nibble(((cmd << 4) & 0xF0) | 0x00, delay)?;
        Ok(())
    }

    pub fn write_data(
        &mut self,
        data: u8,
        delay: &mut cortex_m::delay::Delay,
    ) -> Result<(), I2C::Error> {
        self.write_nibble((data & 0xF0) | Self::REGISTER_SELECT, delay)?;

        self.write_nibble(((data << 4) & 0xF0) | Self::REGISTER_SELECT, delay)?;
        Ok(())
    }

    pub fn print(
        &mut self,
        text: &str,
        delay: &mut cortex_m::delay::Delay,
    ) -> Result<(), I2C::Error> {
        for byte in text.bytes() {
            self.write_data(byte, delay)?;
        }
        Ok(())
    }

    pub fn clear(&mut self, delay: &mut cortex_m::delay::Delay) -> Result<(), I2C::Error> {
        self.write_command(0x01, delay)?;
        delay.delay_ms(2);

        Ok(())
    }
}

/// Entry point to our bare-metal application.
///
/// The `#[rp2040_hal::entry]` macro ensures the Cortex-M start-up code calls this function
/// as soon as all global variables and the spinlock are initialised.
///
/// The function configures the RP2040 peripherals, then toggles a GPIO pin in
/// an infinite loop. If there is an LED connected to that pin, it will blink.
#[rp2040_hal::entry]
fn main() -> ! {
    // Grab our singleton objects
    let mut pac = pac::Peripherals::take().unwrap();
    let core = pac::CorePeripherals::take().unwrap();

    // Set up the watchdog driver - needed by the clock setup code
    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);

    // Configure the clocks
    let clocks = hal::clocks::init_clocks_and_plls(
        XTAL_FREQ_HZ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .ok()
    .unwrap();

    let mut delay = cortex_m::delay::Delay::new(core.SYST, clocks.system_clock.freq().to_Hz());

    // The single-cycle I/O block controls our GPIO pins
    let sio = hal::Sio::new(pac.SIO);

    // Set the pins to their default state
    let pins = hal::gpio::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    let mut i2c = I2C::i2c1(
        pac.I2C1,
        pins.gpio14.into_mode(),
        pins.gpio15.into_mode(),
        RateExtU32::kHz(100),
        &mut pac.RESETS,
        clocks.system_clock.freq(),
    );

    let mut lcd = Lcd { i2c: i2c };

    lcd.init(&mut delay).unwrap();

    // Configure GPIO25 as an output
    let mut led_pin = pins.gpio25.into_push_pull_output();
    let mut led_pin_2 = pins.gpio22.into_push_pull_output();
    led_pin_2.set_high().unwrap();
    loop {
        led_pin.set_high().unwrap();
        lcd.clear(&mut delay).unwrap();
        lcd.print("meow", &mut delay).unwrap();
        delay.delay_ms(500);
        led_pin.set_low().unwrap();
        lcd.clear(&mut delay).unwrap();
        lcd.print("mrow", &mut delay).unwrap();
        delay.delay_ms(500);
    }
}

// End of file
