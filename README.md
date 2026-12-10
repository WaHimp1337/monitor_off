# Monitor Off

Небольшое GUI-приложение на Rust для выключения монитора в Windows.

## Возможности

- выключение экрана одной кнопкой;
- повторное включение движением мыши или нажатием клавиши;
- без консольного окна.

## Запуск из исходников

Требуется [Rust](https://www.rust-lang.org/tools/install).

```powershell
cargo run
```

## Сборка `.exe`

```powershell
cargo build --release
```

Готовый файл будет находиться в `target\\release\\monitor_off.exe`.

Программа использует стандартную команду Windows `SC_MONITORPOWER`.
