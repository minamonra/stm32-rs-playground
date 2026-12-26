# stm32-rs-playground / F4

Эксперименты с Rust на STM32F411CE (WeAct Black Pill).

## Структура

- `Cargo.toml` — workspace, общие зависимости (PAC и Embassy).
- `memory.x` — карта памяти F411CE: FLASH 512K @ `0x08000000`, RAM 128K @ `0x20000000`.
- `.cargo/config.toml` — target `thumbv7em-none-eabihf`, runner `probe-rs`, линковка `-Tlink.x`.
- `00_blink/` — мигалка PC13 на PAC (`stm32f4`), без async. Прямой доступ к регистрам, как в CMSIS.
- `01_blink_emb/` — мигалка PC13 на фреймворке Embassy (`embassy-stm32`). Одна задача, неблокирующая задержка со сном ядра (`WFE`).
- `02_blink_btn/` — мигалка PC13 с переключением скорости (500 мс <-> 100 мс) по кнопке `KEY` (PA0). Две параллельные `async`-задачи, опрос входа и связь через `Signal` + `select`.
- `03_buttons_rtt/` — опрос 5 кнопок (`PB3`–`PB7`) и вывод логов нажатий в консоль через RTT (`defmt` + `probe-rs`).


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
- `probe-rs run` — прошил и держит соединение для RTT-логов (`defmt`).