# 01_blink_emb

Мигалка PC13 на STM32F411CE (WeAct Black Pill) через асинхронный фреймворк **Embassy** (`embassy-stm32`). Одна задача, неблокирующая задержка с уходом ядра в сон (`WFE`).

## Зависимости

Из workspace (`F4/Cargo.toml`):

```toml
cortex-m = { version = "0.7", features = ["critical-section-single-core"] }
cortex-m-rt = "0.7"
panic-halt = "1.0"
embassy-executor = { version = "0.10", features = ["platform-cortex-m", "executor-thread"] }
embassy-stm32 = { version = "0.6", features = ["stm32f411ce", "time-driver-any"] }
embassy-time = { version = "0.5" }
```

В `01_blink_emb/Cargo.toml` — через `workspace = true`:

```toml
[dependencies]
cortex-m.workspace = true
cortex-m-rt.workspace = true
panic-halt.workspace = true
embassy-executor.workspace = true
embassy-stm32.workspace = true
embassy-time.workspace = true
```

## Код

`src/main.rs`: `#![no_std]`, `#![no_main]`, `#[embassy_executor::main]`. Базовая инициализация периферии и системного таймера (`embassy_stm32::init(Default::default())`, частота 16 МГц HSI). Пин PC13 настроен как `Output` с начальным уровнем `Level::High` (погашен, active low). Переключение состояния — через `led.toggle()`, задержка `500` мс — через `Timer::after(...).await` (во время ожидания планировщик переводит процессор в режим энергосбережения).

## Сборка и прошивка

Из корня `F4/`:

```bash
cargo build -p s01_blink_emb --release
cargo run -p s01_blink_emb --release
```

`memory.x` и `.cargo/config.toml` — общие, лежат на уровне `F4/`.
