#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_futures::select::{select, Either};
use embassy_stm32::gpio::{Input, Level, Output, Pull, Speed};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Timer};
use panic_halt as _;

const SLOW_BLINK_MS: u64 = 500;
const FAST_BLINK_MS: u64 = 100;
const POLL_INTERVAL_MS: u64 = 20;

// Потокобезопасный канал для передачи новой задержки из задачи кнопки в задачу светодиода
static BLINK_DELAY_MS: Signal<CriticalSectionRawMutex, u64> = Signal::new();

/// Задача 1: управляет миганием светодиода и мгновенно реагирует на смену скорости
#[embassy_executor::task]
async fn blink_task(mut led: Output<'static>) {
    let mut delay_ms = SLOW_BLINK_MS;

    loop {
        led.toggle();

        // Ждем, что наступит раньше: окончание таймера или приход сигнала от кнопки
        match select(
            Timer::after(Duration::from_millis(delay_ms)),
            BLINK_DELAY_MS.wait(),
        )
        .await
        {
            Either::First(_) => {} // Таймер спокойно дотикал до конца
            Either::Second(new_delay) => delay_ms = new_delay, // Кнопка прислала новую скорость
        }
    }
}

/// Задача 2: опрашивает встроенную кнопку KEY (PA0) каждые 20 мс
#[embassy_executor::task]
async fn button_task(button: Input<'static>) {
    let mut fast_mode = false;
    let mut was_pressed = false;

    loop {
        // Кнопка на BlackPill замыкает пин PA0 на землю (active-low)
        let is_pressed = button.is_low();

        // Ловим момент нажатия (фронт перехода из "не нажата" в "нажата")
        if is_pressed && !was_pressed {
            fast_mode = !fast_mode;
            let new_delay = if fast_mode { FAST_BLINK_MS } else { SLOW_BLINK_MS };
            BLINK_DELAY_MS.signal(new_delay);
        }

        was_pressed = is_pressed;

        // Засыпаем на 20 мс: этого достаточно и для плавного опроса, и для защиты от дребезга
        Timer::after(Duration::from_millis(POLL_INTERVAL_MS)).await;
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    // 1. Базовая инициализация: включает тактирование портов GPIO (от базового генератора 16 МГц HSI),
    // запускает один системный таймер для работы планировщика и возвращает структуру всех пинов.
    let p = embassy_stm32::init(Default::default());

    // 2. Настройка пинов:
    // PC13 — встроенный светодиод (active-low)
    let led = Output::new(p.PC13, Level::High, Speed::Low);
    // PA0 — встроенная кнопка KEY как обычный цифровой вход с подтяжкой к питанию
    let button = Input::new(p.PA0, Pull::Up);

    // 3. Запуск независимых асинхронных задач в планировщике
    spawner.spawn(blink_task(led).unwrap());
    spawner.spawn(button_task(button).unwrap());
}
