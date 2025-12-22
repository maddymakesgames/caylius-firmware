use defmt::unwrap;
use embassy_nrf::{
    gpio::{Level, Output, OutputDrive, Pin},
    interrupt::typelevel::Binding,
    spim::{self, Instance, Spim},
    Peri,
};
use rmk::{
    channel::{ControllerSub, CONTROLLER_CHANNEL},
    controller::Controller,
    event::ControllerEvent,
};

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
    spim: Spim<'d>,
    scs: Output<'d>,
}

impl<'d> NiceViewController<'d> {
    pub fn new(
        cs: Peri<'d, impl Pin>,
        mosi: Peri<'d, impl Pin>,
        sck: Peri<'d, impl Pin>,
        spim: Peri<'d, impl Instance>,
    ) -> Self {
        todo!()
        //let mut spim_config = spim::Config::default();
        //spim_config.frequency = spim::Frequency::K500;

        //Self {
        //    spim: Spim::new_txonly(spim, irq, sck, mosi, spim_config),
        //    scs: Output::new(cs, Level::Low, OutputDrive::Standard)
        //}
    }
}
