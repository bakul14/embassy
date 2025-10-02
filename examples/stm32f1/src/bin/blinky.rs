#![no_std]
#![no_main]

use defmt::*;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::Duration;
use embassy_time::Instant;
use embassy_time::Timer;
use {defmt_rtt as _, panic_probe as _};

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());
    info!("Hello World!");

    let mut led = Output::new(p.PA5, Level::High, Speed::High);
    let mut counter: u32 = 0;
    let mut next_call_time = Instant::now();
    let cycle_loop = Duration::from_millis(100);

    loop {
        next_call_time += cycle_loop;

        debug!("{}, toggle", counter);
        led.toggle();
        counter += 1;

        Timer::at(next_call_time).await;
    }
}
