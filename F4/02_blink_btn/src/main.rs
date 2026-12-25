#![no_std]
#![no_main]

use embassy_executor::Spawner;
use embassy_futures::select::{select, Either};
use embassy_stm32::exti::{self, ExtiInput};
use embassy_stm32::gpio::{Level, Output, Pull, Speed};
use embassy_stm32::mode::Async;
use embassy_stm32::{bind_interrupts, interrupt};
use embassy_sync::blocking_mutex::raw::CriticalSectionRawMutex;
use embassy_sync::signal::Signal;
use embassy_time::{Duration, Timer};
use panic_halt as _;

bind_interrupts!(struct Irqs {
    EXTI0 => exti::InterruptHandler<interrupt::typelevel::EXTI0>;
});

static BLINK_DELAY_MS: Signal<CriticalSectionRawMutex, u64> = Signal::new();

#[embassy_executor::task]
async fn blink_task(mut led: Output<'static>) {
    let mut delay_ms = 500;

    loop {
        led.toggle();

        // Ждем ЛИБО окончания таймера, ЛИБО нового сигнала от кнопки (что наступит раньше)
        match select(
            Timer::after(Duration::from_millis(delay_ms)),
            BLINK_DELAY_MS.wait(),
        )
        .await
        {
            Either::First(_) => {
                // Таймер спокойно дотикал до конца — цикл идет дальше
            }
            Either::Second(new_delay) => {
                // Пришел сигнал от кнопки! Прерываем ожидание таймера и сразу меняем скорость
                delay_ms = new_delay;
            }
        }
    }
}

#[embassy_executor::task]
async fn button_task(mut button: ExtiInput<'static, Async>) {
    let mut fast_mode = false;

    loop {
        // 1. Ждем нажатия
        button.wait_for_falling_edge().await;
        Timer::after(Duration::from_millis(30)).await; // Антидребезг нажатия

        if button.is_low() {
            fast_mode = !fast_mode;
            let new_delay = if fast_mode { 100 } else { 500 };
            BLINK_DELAY_MS.signal(new_delay);

            // 2. Ждем полного отпускания кнопки и гасим дребезг отпускания
            button.wait_for_rising_edge().await;
            Timer::after(Duration::from_millis(30)).await;
        }
    }
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_stm32::init(Default::default());

    let led = Output::new(p.PC13, Level::High, Speed::Low);
    let button = ExtiInput::new(p.PA0, p.EXTI0, Pull::Up, Irqs);

    spawner.spawn(blink_task(led).unwrap());
    spawner.spawn(button_task(button).unwrap());
}
