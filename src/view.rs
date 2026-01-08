use core::convert::Infallible;

use cortex_m::asm::delay;
use defmt::unwrap;
use embassy_nrf::{
    gpio::{Level, Output, OutputDrive, Pin},
    peripherals,
    spim::{BitOrder, Config, Spim},
    Peri,
};
use embedded_graphics::{
    pixelcolor::BinaryColor,
    prelude::{DrawTarget, OriginDimensions, Size},
    primitives::PrimitiveStyle,
    Pixel,
};

use crate::Irqs;

const WIDTH: usize = 160;
const WIDTH_B: usize = WIDTH / 8;
const HEIGHT: usize = 68;
pub const ON_FILL: PrimitiveStyle<BinaryColor> = PrimitiveStyle::with_fill(BinaryColor::On);
pub const OFF_FILL: PrimitiveStyle<BinaryColor> = PrimitiveStyle::with_fill(BinaryColor::Off);

pub struct NiceView<'d> {
    spim: Spim<'d>,
    scs: Output<'d>,
    framebuffer: [[u8; WIDTH_B]; HEIGHT],
    dirty_rows: [u8; HEIGHT],
}

impl<'d> NiceView<'d> {
    pub fn new(
        cs: Peri<'d, impl Pin>,
        mosi: Peri<'d, impl Pin>,
        sck: Peri<'d, impl Pin>,
        spim: Peri<'d, peripherals::SPI3>,
    ) -> Self {
        let mut spim_config = Config::default();
        spim_config.bit_order = BitOrder::LSB_FIRST;

        Self {
            spim: Spim::new_txonly(spim, Irqs, sck, mosi, spim_config),
            scs: Output::new(cs, Level::Low, OutputDrive::Standard),
            framebuffer: [[0; WIDTH_B]; HEIGHT],
            dirty_rows: [0xFF; HEIGHT],
        }
    }

    pub async fn clear(&mut self) {
        self.scs.set_high();
        delay(4);
        unwrap!(self.spim.write(&[0b10100000, 0b00000000, 0b00000000]).await);
        self.scs.set_low();
    }

    async fn write_line(&mut self, addr: u8) {
        self.scs.set_high();
        delay(4);
        unwrap!(self.spim.write(&[0b100_00000, addr]).await);
        unwrap!(self.spim.write(&self.framebuffer[addr as usize]).await);
        unwrap!(self.spim.write(&[0, 0]).await);
        self.scs.set_low();
    }

    async fn write_lines(&mut self, n_dirty_rows: usize) {
        self.scs.set_high();
        delay(4);
        unwrap!(self.spim.write(&[0b100_00000]).await);
        for (i, addr) in self.dirty_rows[0..n_dirty_rows].iter().enumerate() {
            unwrap!(self.spim.write(&[*addr]).await);
            unwrap!(self.spim.write(&self.framebuffer[i]).await);
            unwrap!(self.spim.write(&[0]).await);
        }
        unwrap!(self.spim.write(&[0, 0]).await);
        self.scs.set_low();
    }

    pub async fn hold_data(&mut self) {
        self.scs.set_high();
        delay(4);
        unwrap!(self.spim.write(&[0b000_00000, 0]).await);
        self.scs.set_low();
    }

    pub async fn flush(&mut self) {
        self.scs.set_high();
        delay(4);
        unwrap!(self.spim.write(&[0b100_00000]).await);
        for (row, _) in self
            .dirty_rows
            .iter()
            .enumerate()
            .filter(|(_, b)| **b != 0xFF)
        {
            unwrap!(self.spim.write(&[row as u8]).await);
            unwrap!(self.spim.write(&self.framebuffer[row]).await);
            unwrap!(self.spim.write(&[0]).await);
        }
        unwrap!(self.spim.write(&[0, 0]).await);
        self.scs.set_low();

        self.dirty_rows = [0xFF; HEIGHT];
    }

    // pub fn rect(&mut self, on: bool, x: usize, y: usize, w: usize, h: usize) {
    //     let to_write = if on { 0xFF } else { 0 };

    //     let w = w - 1;
    //     let x2 = (x + w).min(WIDTH);
    //     let starting_byte = x / 8;
    //     let starting_bit = x % 8;
    //     let final_byte = x2 / 8;
    //     let final_bit = x2 % 8;
    //     for y in y..(y + h).min(HEIGHT) {
    //         set_unset_bits(
    //             &mut self.framebuffer[y][starting_byte],
    //             on,
    //             starting_bit as u8,
    //         );

    //         for i in starting_byte..final_byte {
    //             self.framebuffer[y][i] = to_write;
    //         }

    //         set_unset_bits(&mut self.framebuffer[y][final_byte], !on, final_bit as u8);
    //     }
    // }
}

// #[inline(always)]
// const fn set_unset_bits(byte: &mut u8, set: bool, bit: u8) {
//     if set {
//         *byte |= 0xFF_u8 >> bit;
//     } else {
//         *byte &= 0xFF_u8 << (8 - bit);
//     }
// }

impl<'d> OriginDimensions for NiceView<'d> {
    fn size(&self) -> embedded_graphics::prelude::Size {
        Size::new(WIDTH as u32, HEIGHT as u32)
    }
}

impl<'d> DrawTarget for NiceView<'d> {
    type Color = BinaryColor;

    type Error = Infallible;

    fn draw_iter<I>(&mut self, pixels: I) -> Result<(), Self::Error>
    where
        I: IntoIterator<Item = embedded_graphics::Pixel<Self::Color>>,
    {
        for Pixel(coord, color) in pixels.into_iter() {
            if let BinaryColor::On = color {
                self.framebuffer[coord.y as usize][coord.x as usize / 8] |= 1 << (coord.x % 8);
            } else {
                self.framebuffer[coord.y as usize][coord.x as usize / 8] &= !(1 << (coord.x % 8));
            }
            self.dirty_rows[coord.y as usize] = 0;
        }
        Ok(())
    }

    fn clear(&mut self, color: Self::Color) -> Result<(), Self::Error> {
        if color == BinaryColor::On {
            self.framebuffer = [[0xff; WIDTH_B]; HEIGHT];
        } else {
            self.framebuffer = [[0; WIDTH_B]; HEIGHT];
        }

        self.dirty_rows = [1; HEIGHT];

        Ok(())
    }
}
