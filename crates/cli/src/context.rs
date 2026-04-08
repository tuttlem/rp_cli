#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LedState {
    Off,
    On,
}

impl LedState {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::On => "on",
        }
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct SystemStatus {
    runtime: &'static str,
    transport: &'static str,
}

impl SystemStatus {
    pub const fn new(runtime: &'static str, transport: &'static str) -> Self {
        Self { runtime, transport }
    }

    pub const fn runtime(&self) -> &'static str {
        self.runtime
    }

    pub const fn transport(&self) -> &'static str {
        self.transport
    }
}

pub trait LedService {
    fn state(&self) -> Result<LedState, &'static str>;
    fn set_state(&mut self, state: LedState) -> Result<(), &'static str>;
}

pub struct CommandContext<'a> {
    system_status: SystemStatus,
    led_service: &'a mut dyn LedService,
}

impl<'a> CommandContext<'a> {
    pub fn new(system_status: SystemStatus, led_service: &'a mut dyn LedService) -> Self {
        Self {
            system_status,
            led_service,
        }
    }

    pub const fn system_status(&self) -> SystemStatus {
        self.system_status
    }

    pub fn led_state(&self) -> Result<LedState, &'static str> {
        self.led_service.state()
    }

    pub fn set_led_state(&mut self, state: LedState) -> Result<(), &'static str> {
        self.led_service.set_state(state)
    }
}
