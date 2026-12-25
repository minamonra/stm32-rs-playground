#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_stm32::gpio::{Level, Output, Speed};
use embassy_time::{Duration, Timer};
use panic_halt as _;

const BLINK_DELAY_MS: u64 = 500;

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // 1. Базовая инициализация: включает тактирование портов GPIO (от базового генератора 16 МГц HSI),
    // запускает один системный таймер для работы планировщика и возвращает структуру всех пинов.
    let p = embassy_stm32::init(Default::default());

    // 2. Настройка пина PC13 как выхода (заменяет ручную работу с RCC, MODER и OTYPER)
    // Ставим Level::High, чтобы светодиод был погашен при старте (на BlackPill он active-low)
    let mut led = Output::new(p.PC13, Level::High, Speed::Low);

    // 3. Основной асинхронный цикл
    loop {
        // Переключаем состояние пина на противоположное (вместо ручных set_low / set_high)
        led.toggle();

        // Ставим задачу на паузу: планировщик переводит ядро в сон (инструкция WFE)
        // до срабатывания аппаратного таймера, экономя энергию
        Timer::after(Duration::from_millis(BLINK_DELAY_MS)).await;
    }
}
