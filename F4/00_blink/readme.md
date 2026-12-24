# stm32-rs-playground / F4

Эксперименты с Rust на STM32F411CE (WeAct Black Pill). Без HAL, регистры через PAC или Embassy.

## Структура

- `Cargo.toml` — workspace, общие зависимости.
- `memory.x` — карта памяти F411CE: FLASH 512K @ `0x08000000`, RAM 128K @ `0x20000000`.
- `.cargo/config.toml` — target `thumbv7em-none-eabihf`, runner `probe-rs`, линковка `-Tlink.x`.
- `00_blink/` — мигалка PC13 на PAC (`stm32f4`), без async. Прямой доступ к регистрам, как в CMSIS.
- `blink-f411-embassy/` — мигалка PC13 на Embassy: `embassy-executor`, `embassy-stm32`, `embassy-time`, `defmt` через RTT. Пока в `.gitignore`.

## Окружение

Установка Rust:
```
winget install Rustlang.Rustup
```

MSVC Build Tools (нужен `link.exe`):
```
winget install --id Microsoft.VisualStudio.2022.BuildTools --override "--passive --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
```

Target Cortex-M4F:
```
rustup target add thumbv7em-none-eabihf
```

`probe-rs` для прошивки через DAPLink/STLink:
```
cargo install probe-rs-tools
```

## Прошивка

DAPLink по SWD: SWDIO (PA13), SWCLK (PA14), GND, 3.3V. Модель чипа указывается явно — `STM32F411CEUx`, DAPLink сам её не определяет.

Проверка пробника:
```
probe-rs list
```

Сборка и прошивка из каталога проекта:
```
cargo build --release
cargo run --release
```

Runner в `.cargo/config.toml`:
- `probe-rs download` — прошил и вышел, не висит в ожидании Ctrl+C.
- `probe-rs run` — прошил и держит соединение для RTT-логов (`defmt`). Нужен для Embassy-проекта.