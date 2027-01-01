#![no_std]
#![no_main]

use embedded_graphics as eg;
use panic_halt as _;
use wio_terminal as wio;

use eg::{pixelcolor::*, prelude::*, primitives::*};
use embedded_game_of_life::Plane;
use wio::hal::clock::GenericClockController;
use wio::hal::delay::Delay;
use wio::hal::trng::Trng;
use wio::pac::{CorePeripherals, Peripherals};
use wio::prelude::*;
use wio::{entry, Pins};

// 盤面の外周に1マスずつ足した大きさ
const BOARD_SIZE: usize = (160 + 2) * (120 + 2);

#[entry]
fn main() -> ! {
    let mut peripherals = Peripherals::take().unwrap();
    let core = CorePeripherals::take().unwrap();
    let mut clocks = GenericClockController::with_external_32kosc(
        peripherals.gclk,
        &mut peripherals.mclk,
        &mut peripherals.osc32kctrl,
        &mut peripherals.oscctrl,
        &mut peripherals.nvmctrl,
    );
    let mut delay = Delay::new(core.SYST, &mut clocks);
    let sets = Pins::new(peripherals.port).split();
    let trng = Trng::new(&mut peripherals.mclk, peripherals.trng);

    let mut plane = Plane::<BOARD_SIZE>::from_magnification(160, 120, 2).unwrap();
    plane.randomize(trng.random_u64());

    // ディスプレイドライバを初期化する
    let (mut display, _backlight) = sets
        .display
        .init(
            &mut clocks,
            peripherals.sercom7,
            &mut peripherals.mclk,
            58.MHz(),
            &mut delay,
        )
        .unwrap();

    // LCDを黒色で塗りつぶす
    let style = PrimitiveStyleBuilder::new()
        .fill_color(Rgb565::BLACK)
        .build();
    let background =
        Rectangle::with_corners(Point::new(0, 0), Point::new(319, 239)).into_styled(style);
    background.draw(&mut display).unwrap();

    plane.draw(&mut display).unwrap();

    loop {
        //delay.delay_ms(100u16);
        plane.tick();
        plane.draw(&mut display).unwrap();
    }
}
