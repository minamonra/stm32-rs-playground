# 00_blink

Мигалка PC13 на STM32F411CE (WeAct Black Pill) через PAC (`stm32f4`). Без async. Голый цикл с задержкой.

## Зависимости

Из workspace (`F4/Cargo.toml`):

```toml
cortex-m = "0.7"
cortex-m-rt = "0.7"
panic-halt = "0.2"
stm32f4 = { version = "0.15", features = ["stm32f411"] }
```

В `00_blink/Cargo.toml` — через `workspace = true`:

```toml
[dependencies]
cortex-m.workspace = true
cortex-m-rt.workspace = true
panic-halt.workspace = true
stm32f4.workspace = true
```

## Код

`src/main.rs`: `#![no_std]`, `#![no_main]`, `#[entry]`. Включение тактирования GPIOC (`RCC.ahb1enr.gpiocen`), PC13 в output (`GPIOC.moder`, `GPIOC.otyper`), мигание через `BSRR` (`br13` — зажечь, `bs13` — погасить, active low: 0 горит, 1 погашен). Задержка — цикл `nop` на `2_000_000` итераций.

## Сборка и прошивка

```
cargo build --release
cargo run --release
```

`memory.x` и `.cargo/config.toml` — общие, лежат на уровне `F4/`. Runner в `.cargo/config.toml` должен быть `probe-rs download` — чтобы `cargo run` прошивал и сразу выходил, не висел в ожидании Ctrl+C.