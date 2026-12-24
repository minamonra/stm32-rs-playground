#![no_std]
#![no_main]

use cortex_m_rt::entry;
use panic_halt as _;
use stm32f4::stm32f411;

#[entry]
fn main() -> ! {
    let dp = stm32f411::Peripherals::take().unwrap();

    // Тактирование GPIOC (RCC_AHB1ENR, бит 2)
    dp.RCC.ahb1enr.modify(|_, w| w.gpiocen().set_bit());

    // PC13 -> output (MODER13 = 01)
    dp.GPIOC.moder.modify(|r, w| unsafe {
        w.bits((r.bits() & !(0b11 << 26)) | (0b01 << 26))
    });

    // Push-pull (OTYPER13 = 0)
    dp.GPIOC.otyper.modify(|_, w| w.ot13().clear_bit());

    loop {
        // Зажечь: PC13 = 0 (active low)
        dp.GPIOC.bsrr.write(|w| w.br13().set_bit());
        for _ in 0..2_000_000 {
            cortex_m::asm::nop();
        }

        // Погасить: PC13 = 1
        dp.GPIOC.bsrr.write(|w| w.bs13().set_bit());
        for _ in 0..2_000_000 {
            cortex_m::asm::nop();
        }
    }
}