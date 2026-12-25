#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::{Duration, Timer};
use panic_halt as _;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // 1. Инициализация периферии и системных таймеров по умолчанию
    let p = embassy_stm32::init(Default::default());

    // 2. Настройка пина PC13 как выхода (вместо ручной записи в MODER и OTYPER)
    // Изначально ставим High, так как светодиод на BlackPill (STM32F411) инвертирован
    let mut led = Output::new(p.PC13, Level::High, Speed::Low);

    loop {
        // Зажечь (PC13 = 0)
        led.set_low();
        // Асинхронная задержка: процессор уходит в сон (WFE) и не тратит энергию
        Timer::after(Duration::from_millis(500)).await;

        // Погасить (PC13 = 1)
        led.set_high();
        Timer::after(Duration::from_millis(500)).await;
    }
}