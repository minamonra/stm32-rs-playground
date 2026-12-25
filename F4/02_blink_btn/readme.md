# 02_blink_btn

Мигалка PC13 с переключением скорости по встроенной кнопке `KEY` (PA0) на STM32F411CE (WeAct Black Pill). Две параллельные `async`-задачи в **Embassy**, опрос кнопки в цикле и межзадачное взаимодействие без блокировок.

## Зависимости

Дополнительно к базовым зависимостям Embassy из workspace (`F4/Cargo.toml`):

```toml
embassy-sync = "0.7"
embassy-futures = "0.1"
```

В `02_blink_btn/Cargo.toml` — через `workspace = true`:

```toml
[dependencies]
cortex-m.workspace = true
cortex-m-rt.workspace = true
panic-halt.workspace = true
embassy-executor.workspace = true
embassy-stm32.workspace = true
embassy-time.workspace = true
embassy-sync.workspace = true
embassy-futures.workspace = true
```

## Код

`src/main.rs`:
* `main` инициализирует периферию и запускает две фоновые задачи через `spawner.spawn(...)`.
* `button_task` опрашивает пин PA0 (`Input`, `Pull::Up`, active low) каждые `20` мс (что одновременно отсекает дребезг контактов). При нажатии переключает режим (`500` мс ↔ `100` мс) и отправляет новую задержку через `Signal`.
* `blink_task` переключает светодиод (`led.toggle()`) и использует `select(Timer::after(...), BLINK_DELAY_MS.wait()).await` — это позволяет мгновенно прервать текущую паузу при нажатии кнопки, не дожидаясь окончания таймера.

## Сборка и прошивка

Из корня `F4/`:

```bash
cargo build -p s02_blink_btn --release
cargo run -p s02_blink_btn --release
```

`memory.x` и `.cargo/config.toml` — общие, лежат на уровне `F4/`.
