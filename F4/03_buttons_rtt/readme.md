# 03_buttons_rtt

Опрос массива из 5 кнопок (`PB3`–`PB7`) на STM32F411CE (WeAct Black Pill) с выводом событий нажатия и отпускания в консоль ПК через **RTT** (`defmt` + `probe-rs`).

## Зависимости и настройки

В workspace (`F4/Cargo.toml`):

```toml
[workspace.dependencies]
defmt = "0.3"
defmt-rtt = "0.4"
panic-probe = { version = "0.3", features = ["print-defmt"] }

[profile.release]
debug = 2 # Нужен для DWARF-таблиц defmt (не увеличивает размер прошивки во Flash)
```

В `F4/.cargo/config.toml`:

```toml
[target.thumbv7em-none-eabihf]
rustflags = [
  "-C", "link-arg=-Tlink.x",
  "-C", "link-arg=-Tdefmt.x",
]

[env]
DEFMT_LOG = "info"
```

В `03_buttons_rtt/Cargo.toml` — через `workspace = true`:

```toml
[dependencies]
cortex-m.workspace = true
cortex-m-rt.workspace = true
embassy-executor.workspace = true
embassy-stm32.workspace = true
embassy-time.workspace = true
defmt.workspace = true
defmt-rtt.workspace = true
panic-probe.workspace = true
```

## Код

`src/main.rs`:
* Массив из 5 входов `[Input<'static>; 5]` на пинах `PB3`–`PB7` (`Pull::Up`, active low). Embassy автоматически освобождает `PB3` и `PB4` от функций JTAG при инициализации.
* Каждые `20` мс цикл проверяет состояние пинов, отслеживает фронты нажатия/отпускания (с одновременным антидребезгом) и выводит события через `defmt::info!` (также доступен `defmt::println!`).
* При нажатии любой кнопки кратковременно вспыхивает индикаторный светодиод `PC13`.

## Сборка и прошивка

Из корня `F4/`:

```bash
cargo run -p s03_buttons_rtt --release
```

`memory.x` и `.cargo/config.toml` — общие, лежат на уровне `F4/`.
