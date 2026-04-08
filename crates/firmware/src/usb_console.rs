use cli::{BUILTIN_COMMANDS, CliRuntime, CommandContext, LedService, SystemStatus};
use usb_device::{
    UsbError,
    bus::{UsbBus, UsbBusAllocator},
    device::{StringDescriptors, UsbDevice, UsbDeviceBuilder, UsbDeviceState, UsbVidPid},
};
use usbd_serial::SerialPort;

const RX_CHUNK_CAPACITY: usize = 64;
const LINE_BUFFER_CAPACITY: usize = 128;
const TX_BUFFER_CAPACITY: usize = 512;

const PROMPT: &[u8] = b"rp> ";
const OUTPUT_TERMINATOR: &[u8] = b"\r\n";
const LINE_TOO_LONG_RESPONSE: &[u8] = b"err: input line too long";
const INVALID_UTF8_RESPONSE: &[u8] = b"err: input must be utf-8";

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum SessionState {
    Disconnected,
    Connected,
    Ready,
}

pub struct UsbConsole<'a, B: UsbBus> {
    usb_dev: UsbDevice<'a, B>,
    serial: SerialPort<'a, B>,
    runtime: Option<CliRuntime<'static, 'a>>,
    state: SessionState,
    prompt_pending: bool,
    saw_cr: bool,
    line_overflowed: bool,
    line_len: usize,
    line_buffer: [u8; LINE_BUFFER_CAPACITY],
    rx_chunk: [u8; RX_CHUNK_CAPACITY],
    tx_buffer: [u8; TX_BUFFER_CAPACITY],
    tx_len: usize,
    tx_offset: usize,
}

impl<'a, B: UsbBus> UsbConsole<'a, B> {
    pub fn new(usb_bus: &'a UsbBusAllocator<B>) -> Option<Self> {
        let serial = SerialPort::new(usb_bus);
        let usb_dev = UsbDeviceBuilder::new(usb_bus, UsbVidPid(0x1209, 0x0001))
            .strings(&[StringDescriptors::default()
                .manufacturer("rp_cli")
                .product("rp_cli USB Console")
                .serial_number("RPCLI")])
            .ok()?
            .max_packet_size_0(64)
            .ok()?
            .device_class(usbd_serial::USB_CLASS_CDC)
            .build();

        Some(Self {
            usb_dev,
            serial,
            runtime: None,
            state: SessionState::Disconnected,
            prompt_pending: true,
            saw_cr: false,
            line_overflowed: false,
            line_len: 0,
            line_buffer: [0; LINE_BUFFER_CAPACITY],
            rx_chunk: [0; RX_CHUNK_CAPACITY],
            tx_buffer: [0; TX_BUFFER_CAPACITY],
            tx_len: 0,
            tx_offset: 0,
        })
    }

    pub fn attach_command_context(
        &mut self,
        system_status: SystemStatus,
        led_service: &'a mut dyn LedService,
    ) {
        self.runtime = Some(CliRuntime::new(
            &BUILTIN_COMMANDS,
            CommandContext::new(system_status, led_service),
        ));
    }

    pub fn poll(&mut self) {
        if !self.usb_dev.poll(&mut [&mut self.serial]) {
            return;
        }

        self.update_session_state();
        self.flush_tx();

        if self.state != SessionState::Ready {
            return;
        }

        // Keep the transport half-duplex at the line level: finish writing the
        // current response and prompt before accepting the next command line.
        if !self.tx_is_empty() {
            return;
        }

        self.read_input();
        self.flush_tx();
    }

    fn update_session_state(&mut self) {
        let next_state = if self.serial.dtr() {
            SessionState::Ready
        } else if self.usb_dev.state() == UsbDeviceState::Configured {
            SessionState::Connected
        } else {
            SessionState::Disconnected
        };

        if next_state != self.state {
            self.state = next_state;
            match self.state {
                SessionState::Disconnected | SessionState::Connected => {
                    self.clear_line();
                    self.clear_tx();
                    self.prompt_pending = true;
                }
                SessionState::Ready => {
                    self.clear_line();
                    self.prompt_pending = true;
                }
            }
        }

        if self.state == SessionState::Ready && self.prompt_pending && self.tx_is_empty() {
            self.queue_bytes(PROMPT);
            self.prompt_pending = false;
        }
    }

    fn read_input(&mut self) {
        loop {
            match self.serial.read(&mut self.rx_chunk) {
                Ok(0) => break,
                Ok(count) => {
                    for index in 0..count {
                        let byte = self.rx_chunk[index];
                        self.handle_byte(byte);
                    }
                }
                Err(UsbError::WouldBlock) => break,
                Err(_) => {
                    self.reset_after_transport_error();
                    break;
                }
            }
        }
    }

    fn handle_byte(&mut self, byte: u8) {
        match byte {
            b'\r' => {
                self.finish_line();
                self.saw_cr = true;
            }
            b'\n' => {
                if self.saw_cr {
                    self.saw_cr = false;
                } else {
                    self.finish_line();
                }
            }
            _ => {
                self.saw_cr = false;
                if self.line_overflowed {
                    return;
                }

                if self.line_len == LINE_BUFFER_CAPACITY {
                    self.line_overflowed = true;
                    return;
                }

                self.line_buffer[self.line_len] = byte;
                self.line_len += 1;
            }
        }
    }

    fn finish_line(&mut self) {
        if self.line_overflowed {
            self.queue_bytes(LINE_TOO_LONG_RESPONSE);
        } else {
            self.queue_runtime_output();
        }

        if self.line_len == 0 {
            self.queue_bytes(PROMPT);
        } else {
            self.queue_bytes(OUTPUT_TERMINATOR);
            self.queue_bytes(PROMPT);
        }
        self.clear_line();
    }

    fn queue_runtime_output(&mut self) {
        if self.line_len == 0 {
            return;
        }

        let line_bytes = &self.line_buffer[..self.line_len];
        let Ok(line) = core::str::from_utf8(line_bytes) else {
            self.queue_bytes(INVALID_UTF8_RESPONSE);
            return;
        };

        let Some(runtime) = self.runtime.as_mut() else {
            self.queue_bytes(b"err: command runtime unavailable");
            return;
        };

        if let Some(output) = runtime.handle_line(line) {
            self.queue_bytes(output.as_bytes());
        }
    }

    fn queue_bytes(&mut self, bytes: &[u8]) {
        let available = TX_BUFFER_CAPACITY.saturating_sub(self.tx_len);
        let copy_len = bytes.len().min(available);

        if copy_len > 0 {
            self.tx_buffer[self.tx_len..self.tx_len + copy_len].copy_from_slice(&bytes[..copy_len]);
            self.tx_len += copy_len;
        }
    }

    fn flush_tx(&mut self) {
        while self.tx_offset < self.tx_len {
            match self
                .serial
                .write(&self.tx_buffer[self.tx_offset..self.tx_len])
            {
                Ok(0) | Err(UsbError::WouldBlock) => break,
                Ok(count) => {
                    self.tx_offset += count;
                }
                Err(_) => {
                    self.clear_tx();
                    break;
                }
            }
        }

        if self.tx_offset == self.tx_len {
            self.clear_tx();
        }
    }

    fn clear_line(&mut self) {
        self.line_len = 0;
        self.saw_cr = false;
        self.line_overflowed = false;
    }

    fn clear_tx(&mut self) {
        self.tx_len = 0;
        self.tx_offset = 0;
    }

    fn reset_after_transport_error(&mut self) {
        self.clear_line();
        self.clear_tx();
        self.prompt_pending = true;
    }

    fn tx_is_empty(&self) -> bool {
        self.tx_len == 0
    }
}
