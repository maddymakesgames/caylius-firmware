use defmt::unwrap;
use embassy_nrf::{
    gpio::{Level, Output, OutputDrive, Pin},
    peripherals, Peri,
};
use embassy_time::Instant;
use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{Point, Size},
    primitives::{self, PrimitiveStyle, StyledDrawable},
};
use rmk::{
    ble::BleState,
    channel::{ControllerSub, CONTROLLER_CHANNEL},
    controller::Controller,
    event::ControllerEvent,
    types::{
        action::{Action, KeyAction},
        keycode::KeyCode,
    },
};

use crate::view::{NiceView, OFF_FILL, ON_FILL};

#[allow(dead_code)]
pub struct BLEConnectionLed<'d> {
    pin: Output<'d>,
    sub: ControllerSub,
}

impl<'d> BLEConnectionLed<'d> {
    #[allow(dead_code)]
    pub fn new(pin: Peri<'d, impl Pin>) -> Self {
        Self {
            pin: Output::new(pin, Level::Low, OutputDrive::Standard),
            sub: unwrap!(CONTROLLER_CHANNEL.subscriber()),
        }
    }
}

impl<'d> Controller for BLEConnectionLed<'d> {
    type Event = ControllerEvent;

    async fn process_event(&mut self, event: Self::Event) {
        if let ControllerEvent::SplitCentral(connected) = event {
            if connected {
                self.pin.set_high();
            } else {
                self.pin.set_low();
            }
        }
    }

    async fn next_message(&mut self) -> Self::Event {
        self.sub.next_message_pure().await
    }
}

#[allow(dead_code)]
pub struct PeriConnectionLed<'d> {
    pin: Output<'d>,
    sub: ControllerSub,
    ble_id: usize,
}

impl<'d> PeriConnectionLed<'d> {
    #[allow(dead_code)]
    pub fn new(pin: Peri<'d, impl Pin>, id: usize) -> Self {
        Self {
            pin: Output::new(pin, Level::Low, OutputDrive::Standard),
            sub: unwrap!(CONTROLLER_CHANNEL.subscriber()),
            ble_id: id,
        }
    }
}

impl<'d> Controller for PeriConnectionLed<'d> {
    type Event = ControllerEvent;

    async fn process_event(&mut self, event: Self::Event) {
        if let ControllerEvent::SplitPeripheral(id, connected) = event {
            if self.ble_id == id {
                if connected {
                    self.pin.set_high();
                } else {
                    self.pin.set_low();
                }
            }
        }
    }

    async fn next_message(&mut self) -> Self::Event {
        self.sub.next_message_pure().await
    }
}

pub struct NiceViewController<'d> {
    display: NiceView<'d>,
    sub: ControllerSub,
    last_hold: Instant,
}

impl<'d> NiceViewController<'d> {
    pub async fn new(
        cs: Peri<'d, impl Pin>,
        mosi: Peri<'d, impl Pin>,
        sck: Peri<'d, impl Pin>,
        spim: Peri<'d, peripherals::SPI3>,
    ) -> Self {
        let mut display = NiceView::new(cs, mosi, sck, spim);
        display.clear().await;
        Self {
            display,
            sub: unwrap!(CONTROLLER_CHANNEL.subscriber()),
            last_hold: Instant::now(),
        }
    }
}

impl<'d> Controller for NiceViewController<'d> {
    type Event = ControllerEvent;

    async fn process_event(&mut self, event: Self::Event) {
        if self.last_hold.elapsed().as_millis() >= 500 {
            self.display.hold_data().await;
        }

        match event {
            ControllerEvent::BleState(_, state) => {
                let style = if let BleState::Connected = state {
                    &ON_FILL
                } else {
                    &OFF_FILL
                };
                primitives::Rectangle::new(Point::new(8, 8), Size::new(32, 32))
                    .draw_styled(style, &mut self.display);
            }
            ControllerEvent::SplitCentral(connected)
            | ControllerEvent::SplitPeripheral(_, connected) => {
                let style = if connected { &ON_FILL } else { &OFF_FILL };
                primitives::Circle::new(Point::new(64, 16), 8)
                    .draw_styled(style, &mut self.display);
            }
            ControllerEvent::Key(_, KeyAction::Single(Action::Key(KeyCode::A))) => {
                self.display.clear().await;
            }
            _ => {}
        }
        self.display.flush().await;
    }

    async fn next_message(&mut self) -> Self::Event {
        self.sub.next_message_pure().await
    }
}

pub struct ResetController<'d> {
    sub: ControllerSub,
    reset_pin: Output<'d>,
}

impl<'d> ResetController<'d> {
    pub fn new(reset: Peri<'d, impl Pin>) -> Self {
        ResetController {
            sub: unwrap!(CONTROLLER_CHANNEL.subscriber()),
            reset_pin: Output::new(reset, Level::High, OutputDrive::Standard),
        }
    }
}

impl<'d> Controller for ResetController<'d> {
    type Event = ControllerEvent;

    async fn process_event(&mut self, event: Self::Event) {
        if let ControllerEvent::Key(_, KeyAction::Single(Action::Key(KeyCode::User10))) = event {
            cortex_m::peripheral::SCB::sys_reset()
        }
    }

    async fn next_message(&mut self) -> Self::Event {
        self.sub.next_message_pure().await
    }
}
