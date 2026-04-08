#![no_std]
#![no_main]

use cli::{LedService, LedState, SystemStatus};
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
const RUNTIME_NAME: &str = "rp_cli";
const TRANSPORT_NAME: &str = "usb-cdc";

struct BoardLed<P>
where
    P: OutputPin,
{
    pin: P,
    state: LedState,
}

impl<P> BoardLed<P>
where
    P: OutputPin,
{
    fn new(mut pin: P) -> Result<Self, P::Error> {
        pin.set_low()?;

        Ok(Self {
            pin,
            state: LedState::Off,
        })
    }
}

impl<P> LedService for BoardLed<P>
where
    P: OutputPin,
{
    fn state(&self) -> Result<LedState, &'static str> {
        Ok(self.state)
    }

    fn set_state(&mut self, state: LedState) -> Result<(), &'static str> {
        let result = match state {
            LedState::Off => self.pin.set_low(),
            LedState::On => self.pin.set_high(),
        };

        match result {
            Ok(()) => {
                self.state = state;
                Ok(())
            }
            Err(_) => Err("led hardware unavailable"),
        }
    }
}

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

    let mut led = BoardLed::new(pins.gpio25.into_push_pull_output()).unwrap_or_else(|_| halt());
    let system_status = SystemStatus::new(RUNTIME_NAME, TRANSPORT_NAME);
    console.attach_command_context(system_status, &mut led);

    loop {
        console.poll();
    }
}

fn halt() -> ! {
    loop {
        core::hint::spin_loop();
    }
}
