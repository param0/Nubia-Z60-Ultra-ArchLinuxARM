<a href="https://param0.github.io/Nubia-Z60-Ultra-ArchLinuxARM/?lang=ru"><img src="assets/banner.jpg" width="100%" alt="Arch Linux ARM на nubia Z60 Ultra"></a>

# Arch Linux ARM на nubia Z60 Ultra

Полноценный Mainline Linux 7.2 и Arch Linux ARM (aarch64) на nubia Z60 Ultra (cerro / NX721J): 120 Гц OLED, все четыре камеры, сотовая связь, звонки, SMS, Wi-Fi 7 и мобильные оболочки Denial Mobile, CheipOS и Phosh.

**[Скачать релиз](../../releases/latest)** &nbsp;·&nbsp; **[Попробовать установщик в браузере](https://param0.github.io/Nubia-Z60-Ultra-ArchLinuxARM/?lang=ru#install)** &nbsp;·&nbsp; [Страница проекта](https://param0.github.io/Nubia-Z60-Ultra-ArchLinuxARM/?lang=ru) &nbsp;·&nbsp; [In English](README.md)

## Что работает

<a href="https://param0.github.io/Nubia-Z60-Ultra-ArchLinuxARM/?lang=ru#works"><picture><source media="(prefers-color-scheme: dark)" srcset="assets/status-ru-dark.svg"><img src="assets/status-ru-light.svg" width="100%" alt="Arch Linux ARM на nubia Z60 Ultra"></picture></a>

Яркая плитка работает, с рамкой — частично, серая — пока нет. На [странице проекта](https://param0.github.io/Nubia-Z60-Ultra-ArchLinuxARM/?lang=ru#works) плитки можно нажимать, а ниже те же подробности списком:

<details>
<summary><b>Подробный список возможностей</b></summary>
<br>

- **Экран 120 Гц**. 1116×2480 при 120 Гц, аппаратное ускорение freedreno (Vulkan и OpenGL) и нативный вырез подэкранной камеры.
- **Сенсор**. Goodix GT9916 по SPI: мультитач, щипок для зума и автоотключение экрана у уха во время звонка.
- **Все 4 камеры**. Ультраширик OV50E40, основная IMX800, телевик OV64B и фронтальная UDC OV12D2Q в нативном приложении cerro-camera (Rust + Slint) + виртуальные камеры для звонков.
- **Wi-Fi 7 и BT**. Qualcomm WCN7850 (ath12k) + Bluetooth BlueZ с аудиопрофилями HFP и A2DP.
- **Звонки и SMS**. Мобильный интернет, голосовые вызовы через GNOME Calls, SMS и датчик приближения.
- **Звук и микрофон**. Стереодинамики и чистый микрофон с настроенным профилем ALSA UCM2 без перегруза.
- **Датчики**. Акселерометр и датчик приближения (iio-sensor-proxy), автоповорот экрана и ориентация фото.
- **USB-C и DP**. Быстрая зарядка, USB OTG и вывод картинки на внешний монитор через DisplayPort Alt-Mode.
- **Вибрация**. Линейный вибромотор для тактильного отклика и звонков.
- **Три оболочки**. Выбор при входе в SDDM: Denial Mobile (Flutter), CheipOS 0.6.42 (Rust/Slint) и Phosh (GTK).
- **Отпечаток**. Подэкранный сканер Goodix GF95xx закрыт прошивкой TrustZone (QSEE TA + LHBM).
- **Чистый образ**. Ноль личных файлов и лишнего софта; при первом запуске генерируются свежие SSH-ключи и расширяется ext4.

</details>

## Установка через браузер (Windows / Linux / macOS)

Нужен разблокированный загрузчик и кастомное Recovery (AERA, TWRP или OrangeFox). Флешка, fastboot и ручная разметка не нужны.

1. Скачайте [архив репозитория](https://github.com/param0/Nubia-Z60-Ultra-ArchLinuxARM/archive/refs/heads/main.zip) и распакуйте его целиком.
2. Запустите `install.cmd` в Windows (Python и `adb`/`fastboot` скачаются сами, если их нет), `./install.sh` в Linux или `install.command` в macOS.
3. Откроется мастер в браузере: он найдёт телефон, сам скачает последний релиз, проверит контрольные суммы и проведёт установку по шагам.

1. **Подготовьте телефон.** Разблокируйте загрузчик, прошейте AERA, TWRP или OrangeFox в раздел recovery и зарядите телефон минимум до 25%.
2. **Запустите автоустановщик.** Распакуйте архив и откройте <code>install.cmd</code> (Windows), <code>./install.sh</code> (Linux) или <code>install.command</code> (macOS).
3. **Выберите схему и размер.** Дуалбут с Android (с резервной копией или чистый), только Arch или переустановка. Образ rootfs и UEFI скачаются и проверятся сами.

<details>
<summary><b>Запуск из командной строки (без браузера)</b></summary>
<br>

```sh
./install.sh --console
```

Все параметры покажет `./install.sh --help`.

</details>

<details>
<summary><b>Учётные данные и оболочки</b></summary>
<br>

В чистом образе v2.0.1 предустановлены **Denial Mobile**, **CheipOS 0.6.42** и **Phosh** (выбираются на экране входа SDDM), нативное приложение **cerro-camera** (4 объектива), **cerro-vcam** (`/dev/video20`, `/dev/video21`), Alacritty и GNOME Calls.

Логин по умолчанию: `alarm` / `alarm` (`root` / `root`) — смените после первого входа.

</details>

## Частые вопросы

<details>
<summary><b>Какие логин и пароль по умолчанию?</b></summary>
<br>

Пользователь: <code>alarm</code> / <code>alarm</code>, root: <code>root</code> / <code>root</code>. Смените пароли после первого входа командой <code>passwd</code>.

</details>

<details>
<summary><b>Можно ли поставить рядом с Windows 11?</b></summary>
<br>

Да! Если нужен триплбут Android + Arch Linux + Windows 11, удобнее сразу использовать установщик <a href="https://param0.github.io/Nubia-Z60-Ultra-Windows/">Windows 11 для Z60 Ultra</a> — он делит память на все три системы сразу.

</details>

<details>
<summary><b>Где лежат резервные копии и логи?</b></summary>
<br>

В папке <code>cerro-install</code> в вашем домашнем каталоге (резервные копии <code>boot</code>, таблицы разделов и данных Android).

</details>

---

Другие проекты для nubia Z60 Ultra (`cerro`): [Windows 11](https://github.com/param0/Nubia-Z60-Ultra-Windows) · [UEFI Boot Menu](https://github.com/param0/Nubia-Z60-Ultra-UEFI) · [Infinity X 17](https://github.com/param0/infinity-x-cerro) · [uwuAOSP 17](https://github.com/param0/uwuaosp-cerro) · [AERA Recovery](https://github.com/param0/aera-cerro-build)
