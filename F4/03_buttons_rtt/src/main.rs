#![no_std]
#![no_main]

use defmt::info;
use defmt_rtt as _; // Обязательный импорт: регистрирует транспорт RTT для defmt
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Input, Level, Output, Pull, Speed};
use embassy_time::{Duration, Timer};
use panic_probe as _; // При панике выведет сообщение об ошибке в консоль probe-rs

const POLL_INTERVAL_MS: u64 = 20;

// Имена кнопок для красивого вывода в консоль
const BUTTON_NAMES: [&str; 5] = ["PB3", "PB4", "PB5", "PB6", "PB7"];

#[embassy_executor::main]
async fn main(_spawner: Spawner) {
    // 1. Базовая инициализация периферии и системного таймера (16 МГц HSI)
    let p = embassy_stm32::init(Default::default());

    // 2. Настройка индикаторного светодиода PC13 (погашен на старте, active-low)
    let mut led = Output::new(p.PC13, Level::High, Speed::Low);

    // 3. Настройка массива из 5 кнопок с внутренней подтяжкой к 3.3V (замыкание на GND)
    // Примечание: PB3 и PB4 по умолчанию после сброса настроены на JTAG,
    // но Embassy автоматически переключает их в обычный режим GPIO при вызове Input::new()
    let buttons = [
        Input::new(p.PB3, Pull::Up),
        Input::new(p.PB4, Pull::Up),
        Input::new(p.PB5, Pull::Up),
        Input::new(p.PB6, Pull::Up),
        Input::new(p.PB7, Pull::Up),
    ];

    // Массив для хранения предыдущего состояния каждой кнопки (для поиска фронта нажатия)
    let mut was_pressed = [false; 5];

    info!("Старт опроса кнопок PB3..PB7. Нажмите любую кнопку...");

    // 4. Основной цикл опроса
    loop {
        let mut any_pressed = false;

        for i in 0..buttons.len() {
            // Кнопка активна при низком уровне (замкнута на GND)
            let is_pressed = buttons[i].is_low();

            // Ловим момент нажатия (переход из false в true)
            if is_pressed && !was_pressed[i] {
                info!("Нажата кнопка: {}", BUTTON_NAMES[i]);
                any_pressed = true;
            }
            // При желании можно отслеживать и отпускание:
            else if !is_pressed && was_pressed[i] {
                info!("Отпущена кнопка: {}", BUTTON_NAMES[i]);
            }

            was_pressed[i] = is_pressed;
        }

        // Короткая вспышка светодиодом PC13 при нажатии любой кнопки
        if any_pressed {
            led.set_low();
        } else {
            led.set_high();
        }

        // Пауза 20 мс: защита от дребезга и передача управления планировщику (сон WFE)
        Timer::after(Duration::from_millis(POLL_INTERVAL_MS)).await;
    }
}
