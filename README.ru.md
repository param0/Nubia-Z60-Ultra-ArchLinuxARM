<div align="center">

<img src="assets/banner.jpg" width="100%" alt="Arch Linux ARM with DenialWM on Nubia Z60 Ultra (cerro)"/>

# Nubia Z60 Ultra — Arch Linux ARM

**Повседневный Mainline Linux 7.2 + Arch Linux ARM (`aarch64`) для Nubia Z60 Ultra (`cerro` / `NX721J`, Snapdragon 8 Gen 3 / SM8650).**

Чистый, «полуголый» базовый образ без лишнего софта и личных данных, но с настроенными мобильными окружениями **Denial Mobile**, **CheipOS 0.6.42**, **Phosh** и **SDDM**, всеми 4 камерами и нативным приложением камеры на Rust, 120 Гц OLED, звонками, автоповоротом и автоустановщиком для **Windows / Linux / macOS**.

![Kernel](https://img.shields.io/badge/Ядро-Mainline%207.2--rc5-283852?style=flat-square)
![Shells](https://img.shields.io/badge/Окружения-Denial%20%7C%20CheipOS%20%7C%20Phosh-191D24?style=flat-square)
![Cameras](https://img.shields.io/badge/Камеры-4%20модуля%20(0.5x%20%2F%201x%20%2F%203x%20%2F%20UDC)-283852?style=flat-square)
![Display](https://img.shields.io/badge/Экран-1116x2480%20%40%20120Гц%20OLED-191D24?style=flat-square)
![Tools](https://img.shields.io/badge/Установщик-Windows%20%7C%20Linux%20%7C%20macOS-283852?style=flat-square)

[English](README.md) · [Русский](README.ru.md) · [Релизы](https://github.com/param0/Nubia-Z60-Ultra-ArchLinuxARM/releases) · [UEFI Загрузчик](https://github.com/param0/Nubia-Z60-Ultra-UEFI)

</div>

---

## Статус железа

| Подсистема | Статус | Подробности |
| :--- | :---: | :--- |
| **Экран и GPU** | Работает | 1116×2480 @ **120 Гц** OLED, Adreno 750 (`freedreno` / Mesa Vulkan и OpenGL) |
| **Тачскрин** | Работает | Goodix GT9916 (`goodix_berlin_spi`, 10 касаний + зум двумя пальцами) |
| **Все 4 камеры** | Работает | Ширик `0.5×` (OV50E40), Основная `1×` (IMX800), Перископ `3×` (OV64B), Фронталка UDC (OV12D2Q) с аппаратным AF/MF, EV, вспышкой и виртуальными камерами `v4l2loopback` |
| **Вырез под UDC-фронталку** | Работает | Точный чёрный OLED-вырез `#000000` (не зависит от масштаба) в `cerro-camera` и в системном слое Denial Mobile (`cerro_denial_desktop`) |
| **Wi-Fi 7 и Bluetooth** | Работает | Qualcomm WCN7850 (`ath12k` + BlueZ HFP/A2DP) |
| **Связь / Звонки / SMS** | Работает | ModemManager + `gnome-calls` + `cerro-call-proximity` (гасит экран и блокирует тач у уха) |
| **Звук и микрофоны** | Работает | WCD9395 + настроенный ALSA UCM2 (`ADC1=15`, `TX_DEC0=98` — чистый голос без перегруза) |
| **Датчики и автоповорот** | Работает | Акселерометр + приближение (`iio-sensor-proxy`, `cerro-denial-rotate`, ориентация фото) |
| **USB-C / Зарядка / OTG** | Работает | Быстрая зарядка, вывод видео DisplayPort Alt-Mode, USB OTG |
| **Вибромотор** | Работает | AW86927 |
| **Подэкранный отпечаток** | В работе / Заблокирован | Goodix GF95xx (`qup0_se3`) заперт в TrustZone (`goodixfp.mbn` QSEE TA + требуется аппаратный OLED LHBM) |

---

## Предустановленные окружения (выбираются в SDDM)

Образ **максимально чистый и полуголый** — без личных файлов, аккаунтов, Steam, Telegram, прокси/VPN, кэшей и фотографий. Оставлены только базовые утилиты и настроенные оболочки:

1. **Denial Mobile** — современная Flutter-оболочка на Wayland с нашим **нативным плагином UDC-выреза** (`cerro_denial_desktop`), автоповоротом (`cerro-denial-rotate.service`), гашением экрана у уха в звонках (`cerro-call-proximity.service`) и русской клавиатурой.
2. **CheipOS 0.6.42** — Rust/Slint оболочка со всеми правками под Z60 Ultra: 4 камеры, фикс песочницы `/dev/media` (работают приложения Linux и плавающие окна), полный русский перевод (1111 строк), исправленная шторка, SMS и форма значков.
3. **Phosh** — классическая мобильная оболочка GTK/Wayland.
4. **Базовые утилиты** — независимое приложение камеры **`cerro-camera`** (Rust + Slint: 4 модуля, фокус по тапу, живые ползунки EV/MF, зум 2 пальцами, подсветка фронталки), виртуальные камеры **`cerro-vcam`** (`/dev/video20` фронталка + `/dev/video21` основная для видеозвонков и кружков), **Alacritty + Zsh + Fastfetch**, **GNOME Calls**.

### Логин и пароль по умолчанию (смените после первого входа!)

| Учётная запись | Логин | Пароль |
| :--- | :---: | :---: |
| **Пользователь** | `alarm` | `alarm` |
| **Root** | `root` | `root` |

> При первом запуске `cerro-firstboot.service` сам сгенерирует новые ключи SSH-хоста и расширит ext4-раздел на весь выделенный объём.

---

## Быстрая установка (Windows / Linux / macOS)

1. Скачайте **`cerro-arch-rootfs-v2.0.0.tar.zst`** (все части `.part*`, если архив разбит) из [Релизов](https://github.com/param0/Nubia-Z60-Ultra-ArchLinuxARM/releases) и **`boot-cerro.img`** из [релизов UEFI](https://github.com/param0/Nubia-Z60-Ultra-UEFI/releases).
2. Перезагрузите телефон в кастомное Recovery (**AERA / TWRP / OrangeFox**) и подключите по USB-C.
3. Запустите интерактивный автоустановщик из папки `tools/`:

| Система | Запуск |
| :--- | :--- |
| **Linux** | `./tools/install-cerro.sh` (или `python3 tools/install-cerro.py`) |
| **Windows** | Двойной клик по `tools\install-cerro.cmd` |
| **macOS** | Двойной клик по `tools/install-cerro.command` |

### Режимы установки
- **Режим 1 — Dual-Boot с полным бэкапом и переносом `userdata`**: сохраняет `/data` (приложения, настройки, ключи), уменьшает `userdata` на выбранный объём ГБ под Arch ARM + 512 МБ ESP, ставит Arch ARM и UEFI, просит пройти первичную настройку Android без пароля и переносит все данные обратно.
- **Режим 2 — Dual-Boot (чистая установка)**: выделяет заданное число ГБ под Arch ARM без копирования `/data`.
- **Режим 3 — Arch Linux ARM на весь накопитель (Full-Disk)**: отдаёт всё пространство `userdata` (~230+ ГБ) под ESP + Arch ARM.
