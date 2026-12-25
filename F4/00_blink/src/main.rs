#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32f4::stm32f411;

// Примерное количество пустых тактов для задержки ~500 мс на базовой частоте (16 МГц HSI)
const NOP_DELAY_COUNT: u32 = 2_000_000;

#[entry]
fn main() -> ! {
    // 1. Забираем монопольное владение периферией микроконтроллера
    let p = stm32f411::Peripherals::take().unwrap();

    // 2. Включаем тактирование порта GPIOC на шине AHB1 (RCC_AHB1ENR, бит 2)
    // Без тактирования запись в регистры порта не даст эффекта
    p.RCC.ahb1enr.modify(|_, w| w.gpiocen().set_bit());

    // 3. Настраиваем пин PC13 на выход (Output):
    // В регистре MODER каждому пину отведено 2 бита. Для PC13 это биты 26..27.
    // Очищаем их (0b11 << 26) и записываем 0b01 (General purpose output mode)
    p.GPIOC.moder.modify(|r, w| unsafe {
        w.bits((r.bits() & !(0b11 << 26)) | (0b01 << 26))
    });

    // Тип выхода: Push-Pull (двухтактный выход, OTYPER13 = 0)
    p.GPIOC.otyper.modify(|_, w| w.ot13().clear_bit());

    // 4. Бесконечный цикл с блокирующей задержкой
    loop {
        // Зажечь светодиод: подаем логический 0 (PC13 = Low, active-low на BlackPill)
        // Используем атомарный регистр BSRR (Bit Set/Reset Register), бит сброса BR13
        p.GPIOC.bsrr.write(|w| w.br13().set_bit());
        for _ in 0..NOP_DELAY_COUNT {
            cortex_m::asm::nop(); // Ядро крутится вхолостую на 100% мощности
        }

        // Погасить светодиод: подаем логическую 1 (PC13 = High), бит установки BS13
        p.GPIOC.bsrr.write(|w| w.bs13().set_bit());
        for _ in 0..NOP_DELAY_COUNT {
            cortex_m::asm::nop();
        }
    }
}
