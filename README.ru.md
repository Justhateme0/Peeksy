# Peeksy — русский

<div align="center">

<img src="assets/peeksy-demo.gif" alt="Анимированная демонстрация Peeksy" width="900">

### Быстрый поиск для Windows с аккуратным стеклянным интерфейсом

[![Последний релиз](https://img.shields.io/github/v/release/Justhateme0/Peeksy?style=flat-square&color=ff8fb8)](https://github.com/Justhateme0/Peeksy/releases/latest)
[![Windows](https://img.shields.io/badge/Windows-10%202004%2B-5b8cff?style=flat-square)](https://github.com/Justhateme0/Peeksy/releases/latest)
[![Rust](https://img.shields.io/badge/built%20with-Rust-DEA584?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)

[Русский](README.ru.md) · [English](README.en.md) · [English version](README.en.md)

</div>

Peeksy — отдельное приложение для Windows, которое ищет приложения, файлы, папки и музыку по одной горячей клавише. Интерфейс вдохновлён Google Pixel и Material Design. В нём есть скруглённые углы, плавное открытие и закрытие, темы и опциональное размытие рабочего стола.

## Возможности

- **Поиск приложений, файлов, папок и музыки** в одном поле
- **Открытие, показ в папке, копирование, перенос и drag-and-drop** без выхода из лаунчера
- **Предпрослушивание музыки** через мультимедийный стек Windows
- **Поиск текста на экране** через Windows OCR
- **Размытие фона** с режимами «Выкл», «Лёгкое», «Среднее» и «Сильное»
- **Русский и английский интерфейс**, светлая и тёмная темы, шесть палитр
- **Работа в трее** и открытие глобальным сочетанием клавиш

## Горячие клавиши

| Действие | Сочетание по умолчанию |
| --- | --- |
| Открыть Peeksy | `Alt + Space` |
| Найти на экране | `Ctrl + Shift + F` |
| Скрыть Peeksy | `Esc` |
| Обновить индекс | `F5` |
| Открыть результат | `Enter` |
| Показать результат в папке | `Shift + Enter` |

Все глобальные сочетания меняются в настройках. Если сочетание уже занято другой программой, Peeksy оставляет рабочее и позволяет выбрать другое.

## Скачать

Установщик находится в разделе [Releases](https://github.com/Justhateme0/Peeksy/releases/latest). В релизе есть:

- `Peeksy-Setup-<версия>-x64.exe` для установки текущему пользователю
- `Peeksy-Portable-<версия>-x64.zip` для portable-запуска
- `Peeksy-Source-<версия>.zip` с полным исходным кодом на Rust

Peeksy работает в Windows 10 версии 2004 и новее, x64. Для установщика и portable-версии Rust не нужен.

## Конфиденциальность

Индекс файлов хранится в памяти. Кадр для OCR создаётся только после команды «Найти на экране» и не сохраняется на диск. Размытие фона делает один снимок монитора при открытии Peeksy, оставляет в памяти только уменьшенную размытую копию на время работы окна и удаляет её после закрытия. Windows OCR использует установленные языковые пакеты.

## Сборка из исходников

Установите Rust stable, MSVC Build Tools и Windows SDK. Затем выполните:

```powershell
cargo test --locked
cargo build --locked --release --target x86_64-pc-windows-msvc
```

Для сборки установщика установите Inno Setup 6 и запустите `ISCC.exe setup.iss` из этой папки.

## Лицензии

Исходники Peeksy опубликованы без отдельной лицензии проекта. Встроенные части Google Sans и зависимости Rust сохраняют исходные лицензии. Подробности находятся в [`assets/OFL.txt`](assets/OFL.txt) и [`assets/ThirdParty.txt`](assets/ThirdParty.txt).
