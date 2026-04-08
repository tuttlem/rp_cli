#![no_std]
#![no_main]

use embedded_hal::digital::OutputPin;
use panic_halt as _;
use rp235x_hal as hal;
use usb_device::bus::UsbBusAllocator;

mod usb_console;

use crate::usb_console::UsbConsole;

#[unsafe(link_section = ".start_block")]
#[used]
pub static IMAGE_DEF: hal::block::ImageDef = hal::block::ImageDef::secure_exe();

const XTAL_FREQ_HZ: u32 = 12_000_000;
const BLINK_DELAY_US: u64 = 500_000;

#[hal::entry]
fn main() -> ! {
    let Some(mut pac) = hal::pac::Peripherals::take() else {
        halt();
    };
    let mut watchdog = hal::Watchdog::new(pac.WATCHDOG);

    let clocks = hal::clocks::init_clocks_and_plls(
        XTAL_FREQ_HZ,
        pac.XOSC,
        pac.CLOCKS,
        pac.PLL_SYS,
        pac.PLL_USB,
        &mut pac.RESETS,
        &mut watchdog,
    )
    .unwrap_or_else(|_| halt());

    let timer = hal::Timer::new_timer0(pac.TIMER0, &mut pac.RESETS, &clocks);
    let sio = hal::Sio::new(pac.SIO);
    let pins = hal::gpio::Pins::new(
        pac.IO_BANK0,
        pac.PADS_BANK0,
        sio.gpio_bank0,
        &mut pac.RESETS,
    );

    let usb_bus = UsbBusAllocator::new(hal::usb::UsbBus::new(
        pac.USB,
        pac.USB_DPRAM,
        clocks.usb_clock,
        true,
        &mut pac.RESETS,
    ));

    let Some(mut console) = UsbConsole::new(&usb_bus) else {
        halt();
    };

    let mut led = pins.gpio25.into_push_pull_output();
    let mut led_is_on = false;
    let mut next_blink_tick = timer.get_counter().ticks() + BLINK_DELAY_US;

    loop {
        let now = timer.get_counter().ticks();

        if now >= next_blink_tick {
            led_is_on = !led_is_on;
            if led_is_on {
                let _ = led.set_high();
            } else {
                let _ = led.set_low();
            }
            next_blink_tick = now + BLINK_DELAY_US;
        }

        console.poll();
    }
}

fn halt() -> ! {
    loop {
        core::hint::spin_loop();
    }
}
