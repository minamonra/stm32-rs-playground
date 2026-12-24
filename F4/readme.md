# blink-f411

Мигалка PC13 на STM32F411CE (WeAct Black Pill) на Rust через PAC, голый цикл с тупой задержкой.
(Работаем в VsCode).

## Окружение

Установка Rust:
```
winget install Rustlang.Rustup
```

Установка MSVC Build Tools (нужен `link.exe`):
```
winget install --id Microsoft.VisualStudio.2022.BuildTools --override "--passive --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Добавление target Cortex-M4F:
```
rustup target add thumbv7em-none-eabihf
```

Установка `probe-rs` для прошивки через DAPLink:
```
cargo install probe-rs-tools
```

## Проект

```
cargo new blink-f411
cd blink-f411
```

`Cargo.toml`:
```toml
[dependencies]
cortex-m = "0.7"
cortex-m-rt = "0.7"
panic-halt = "0.2"
stm32f4 = { version = "0.15", features = ["stm32f411"] }

[profile.release]
panic = "abort"
opt-level = "s"
```

`memory.x`:
```
MEMORY
{
  FLASH : ORIGIN = 0x08000000, LENGTH = 512K
  RAM   : ORIGIN = 0x20000000, LENGTH = 128K
}
```

`.cargo/config.toml`:
```toml
[build]
target = "thumbv7em-none-eabihf"

[target.thumbv7em-none-eabihf]
runner = "probe-rs download --chip STM32F411CEUx"
rustflags = ["-C", "link-arg=-Tlink.x"]
```

`download` вместо `run` — чтобы `cargo run` прошивал и сразу выходил, не висел в ожидании Ctrl+C.

`src/main.rs`: `#![no_std]`, `#![no_main]`, включение тактирования GPIOC, PC13 в output, мигание через BSRR (active low — 0 горит, 1 погашен).

## Сборка и прошивка

```
cargo build --release
cargo run --release
```

DAPLink подключается по SWD: SWDIO (PA13), SWCLK (PA14), GND, 3.3V. Модель чипа указывается явно — `STM32F411CEUx`, DAPLink сам её не определяет.

## Проверка наличия программатора

```
probe-rs list
```

Должен показаться CMSIS-DAP.