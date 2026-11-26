# Nubia Z60 Ultra (`cerro` / `NX721J`) — Arch Linux ARM (`aarch64`) + Phosh 120 Гц

**[English](README.md) | [Русский](README.ru.md)**

> **Требуется кастомный UEFI:** система запускается через наш EDK2 UEFI с поддержкой 10 ГБ ОЗУ и меню тройной загрузки:
> 👉 **[param0/Nubia-Z60-Ultra-UEFI](https://github.com/param0/Nubia-Z60-Ultra-UEFI/blob/main/README.ru.md)**

Mainline-ядро **Linux `7.2.0-rc5`** + **Arch Linux ARM (`aarch64`)** + **Phosh 0.59** для **Nubia Z60 Ultra (`cerro` / `NX721J`, Qualcomm SM8650 / Snapdragon 8 Gen 3)** с тройной загрузкой рядом со стоковым Android и **[AERA Recovery](https://github.com/param0/aera-cerro-build)**.

Готовые артефакты (ядро `Image`, дерево устройств `sm8650-nubia-cerro.dtb`, модули ядра `modules-7.2.0-rc5-cerro-arch.tar.gz`, аудио-топология, UCM2, демон жестов и systemd-сервисы) выложены в **[Релизах (Releases)](https://github.com/param0/Nubia-Z60-Ultra-ArchLinuxARM/releases)**.

---

## Что работает и что не работает

| Подсистема | Статус | Примечания |
|---|---|---|
| **Экран (Raydium RM692H0 OLED)** | Работает | Нативные **1116×2480 @ 120 Гц**, DSC, без артефактов, регулировка яркости (`ae94000.dsi.0`) |
| **GPU (Adreno 750)** | Работает | Аппаратное ускорение Freedreno OpenGL ES 3.2 (`FD750`) + Turnip Vulkan, GMU v4.2.20 |
| **ОЗУ (RAM)** | Работает | Полные **10 ГБ (`9.8 GiB` доступно)** через [Nubia-Z60-Ultra-UEFI](https://github.com/param0/Nubia-Z60-Ultra-UEFI/blob/main/README.ru.md) |
| **Тачскрин (Goodix Berlin-D)** | Работает | Мультитач + жест «Назад» от краёв экрана с учётом ориентации и закрытием клавиатуры (`cerro-back-gesture`) |
| **Wi-Fi 7 (`wlp1s0`, WCN7850)** | Работает | Полноценный PCIe Wi-Fi (`ath12k`) |
| **Bluetooth 5.4 (`hci0`)** | Работает | Прошивка `BTFW.HAMILTON.2.0.1` |
| **4G LTE мобильный интернет и SMS** | Работает | Автоподключение через `ModemManager` (`qmapmux0.0`), исправлены endpoint'ы IPA v5.5 (`EP 24 / EP 22`), авто-восстановление SIM `icc→uicc` |
| **Звук: стереодинамики и разговорный динамик** | Работает | 2× AW88261 (`SM8650-CERRO-tplg-sd1-mic.bin`), профили PipeWire `HiFi (Mic, Speaker)` и `HiFi (Earpiece, Mic)` |
| **Звук: микрофон** | Работает | `AMIC1` через `TX_CODEC_DMA_TX_3` (DAI 120) + `SWR_MIC0` (`LPASS v9.2`), работает в приложениях и мессенджерах (Telegram/Discord/SIP) |
| **Батарея и зарядка** | Работает | `qcom_battmgr` — процент заряда и статус зарядки в верхней панели Phosh |
| **USB-C OTG и зарядка** | Работает | Dual-role OTG (`dr_mode = "otg"`, `usb-role-switch`) + модули `exfat.ko` и `ntfs3.ko` (проверено с Type-C флешкой 120 ГБ) |
| **Phosh 0.59 + клавиатура Stevia** | Работает | Кнопка **Docked / Undocked** в быстрых настройках (`Chassis: tablet`), плавный интерфейс 120 Гц |
| **Включение экрана при холодном старте** | Особенность | После запуска нужно один раз выключить и включить экран кнопкой питания для завершения инициализации RM692H0 (`0xff → 0x9c`) |
| **Звук в обычных сотовых звонках** | Пока нет | В mainline SM8650 нет таблицы калибровки `VCPM/VCCD` для моста ADSP↔модем и VoLTE/IMS; звонки через мессенджеры/SIP работают полностью |
| **Автоповорот экрана (акселерометр)** | Пока нет | ST LSM6DSO висит на ADSP SEE/FastRPC (в mainline пока нет моста FastRPC→IIO); ручной поворот работает в шторке |
| **Камеры** | Пока нет | CAMSS/CCI включены в DTS, драйверы сенсоров (IMX800/OV64B/OV50E) пока не портированы |

---

## Ключевые исправления в этом релизе

1. **Нативный OLED 120 Гц RM692H0 (`kernel/drivers/panel-raydium-rm692h0.c`):**
   - Исправлен чёрный экран: убран флаг `MIPI_DSI_MODE_NO_EOT_PACKET`, сохранён `MIPI_DSI_MODE_LPM` для команд DCS/яркости, начальная яркость `0x51` выставлена на `3515`.
2. **Приём трафика 4G LTE (`drivers/net/ipa/data/ipa_data-v5.5.c`):**
   - Исправлена ошибка mainline-ядра (скопированные из IPA v5.0 номера endpoint'ов): `IPA_ENDPOINT_AP_MODEM_RX` `23 → 24`, `IPA_ENDPOINT_MODEM_AP_RX` `21 → 22`. Это починило как `RX = 0` в 4G LTE, так и зависание при `systemctl reboot`.
   - Добавлено udev-правило `/etc/udev/rules.d/99-cerro-ipa-pm.rules` (`power/control=on` для `3f40000.ipa`).
3. **Микрофон и разговорный динамик (`audio/SM8650-CERRO-tplg-sd1-mic.bin` + `audio/ucm2/`):**
   - Топология `MultiMedia2 Capture` перемаршрутизирована с `TERTIARY_MI2S_TX` на `TX_CODEC_DMA_TX_3` (DAI 120, `HW_IF_TYPE=1`, `IDX=4`, SHA256 `67a093d0...`).
   - Исправлены имена микшеров и маршрутизация UCM2 под SM8650 LPASS v9.2 (`SWR_MIC4 → SWR_MIC0`, `ADC_LP → ADC_NORMAL`, `ADC1 Volume 20`, `TX_DEC0 Volume 108`).
4. **USB-C OTG Dual-Role (`kernel/dts/sm8650-nubia-cerro.dts`):**
   - Включены `dr_mode = "otg"`, `usb-role-switch`, `role-switch-default-mode = "peripheral"`, собраны `exfat.ko` и `ntfs3.ko`.
5. **Жест «Назад» с учётом ориентации (`gestures/cerro-back-gesture.c`):**
   - Читает тачскрин Goodix напрямую, определяет портретную/альбомную ориентацию через `DisplayConfig`, сначала закрывает клавиатуру Stevia, если она открыта, иначе отправляет «Назад» (`Alt+Left` / `XF86Back`).

## Все исправления и зачем нужно каждое из них

Все проблемы диагностированы напрямую на самом устройстве (логи `dmesg`, диагностика QMI/IPA/ADSP, ALSA UCM2 и живые тесты на железе):

| # | Исправление | Симптом без него |
|---|---|---|
| 1 | `panel-raydium-rm692h0.c`: убрать `NO_EOT_PACKET`, сохранить `MIPI_DSI_MODE_LPM`, `0x51` = `3515` | Нативный OLED 120 Гц остаётся полностью чёрным (`power_mode=0xff ret=-61`) |
| 2 | `ipa_data-v5.5.c`: `AP_MODEM_RX` `23 → 24`, `MODEM_AP_RX` `21 → 22` + `99-cerro-ipa-pm.rules` | 4G LTE получает IPv4 и шлёт TX-пакеты, но `RX = 0` (100% потерь) и `systemctl reboot` зависает |
| 3 | `cerro-modem-init.sh`: авто `uim-sim-power-off/on` при падении SIM в режим `icc` | После жёстких ребутов SIM иногда застревает в 2G `icc` (`sim-missing` в ModemManager) |
| 4 | `SM8650-CERRO-tplg-sd1-mic.bin`: `TERTIARY_MI2S_TX` (21) → `TX_CODEC_DMA_TX_3` (120) | Микрофон записывает полную тишину (`rms = 0`) |
| 5 | UCM2 `HiFi.conf`: `SWR_MIC4 → SWR_MIC0`, `ADC_LP → ADC_NORMAL`, точные имена контролов + усиление | На SM8650 LPASS v9.2 на `SWR_MIC4` только стартовый щелчок и нули; `alsaucm` падает на неверных именах |
| 6 | `sm8650-nubia-cerro.dts`: `dr_mode = "otg"`, `usb-role-switch`, `exfat.ko` + `ntfs3.ko` | USB-C флешки (в т.ч. 120 ГБ exFAT/NTFS) не получают питание и не определяются |
| 7 | `mkfs.ext4 -O ^orphan_file` + заливка по ADB + онлайн `resize2fs` | `e2fsck 1.46.6` в AERA Recovery отвергает `FEATURE_C12`; UEFI Mass Storage перезагружается по watchdog через ~90с |
| 8 | `pacman.conf`: `DisableSandbox`, `IgnorePkg = linux-aarch64` + полный `pacman -Syu` | `pacman` падает с ошибкой Landlock-песочницы; частичное обновление ломает `kgx`/`gnome-control-center` |
| 9 | Замена `squeekboard` на `stevia 0.59` + `cerro-back-gesture.c` | Экранная клавиатура не открывается или микроскопическая; нет жеста «Назад» и закрытия клавиатуры |
| 10 | Маскировка `systemd-backlight`, `cerro-brightness.service`, `hostnamectl chassis tablet` | После ребута яркость сбрасывается в `140`; `chassis handset` скрывает кнопку Docked/Undocked в Phosh |

<details>
<summary><b>Подробный технический разбор: все найденные проблемы, причины и точные решения (нажмите, чтобы раскрыть)</b></summary>

### 1. Нативный OLED 120 Гц Raydium RM692H0 — исправление чёрного экрана (`panel-raydium-rm692h0.c`)
- **Проблема:** С исходным драйвером из `LOA_Nubia_Z60U` DRM-контроллер запускался, но экран оставался полностью чёрным (`power_mode=0xff ret=-61`).
- **Причина:** Сверка со стоковым vendor DTSI показала три несоответствия:
  1. Панель требует пакеты EOT (`qcom,mdss-dsi-tx-eot-append`), а в драйвере стоял флаг `MIPI_DSI_MODE_NO_EOT_PACKET`.
  2. В vendor DTSI указано `qcom,bl-dcs-cmd-state = "dsi_lp_mode"` и `qcom,bl-dsc-cmd-state = "dsi_lp_mode"`, но флаг `MIPI_DSI_MODE_LPM` сбрасывался до отправки команд включения и яркости.
  3. Начальная яркость в регистре `0x51` была слишком низкой.
- **Решение:** Убрали `MIPI_DSI_MODE_NO_EOT_PACKET`, сохранили `MIPI_DSI_MODE_LPM` в `rm692h0_enable()` и `rm692h0_bl_update_status()`, задали начальную яркость `0x51` = `0x0d, 0xbb` (`3515`). Итог: нативные **`1116×2480 @ 120 Гц` (`power_mode=0x9c ret=0`), ноль артефактов, полноценное аппаратное ускорение Adreno 750 (`FD750`) OpenGL ES 3.2 + Turnip Vulkan**.

### 2. Мобильный интернет 4G LTE (`RX = 0`) и зависание при `systemctl reboot` (`ipa_data-v5.5.c`)
- **Проблема:** Модем регистрировался в 4G LTE (YOTA `250 11`, сигнал 68%, CS+PS attached), интерфейс `qmapmux0.0` получал IPv4, шлюз и DNS, пакеты уходили (`TX > 0`), но **не приходило ни одного ответного пакета (`RX = 0`)**. Кроме того, мягкая перезагрузка `systemctl reboot` зависала на остановке модема.
- **Причина:** В mainline Linux `drivers/net/ipa/data/ipa_data-v5.5.c` номера endpoint'ов были ошибочно скопированы из старого IPA v5.0 (`AP_MODEM_RX = EP 23`, `MODEM_AP_RX = EP 21`). На SM8650 (IPA v5.5) приёмный канал `APPS_WAN_CONS` — это **EP 24** (EP 23 — это `APPS_WAN_COAL_CONS`), а `Q6_WAN_CONS` — **EP 22**. Linux слушал чужой канал и зависал на команде GSI STOP при перезагрузке.
- **Решение:** Исправили `IPA_ENDPOINT_AP_MODEM_RX` `23 → 24` и `IPA_ENDPOINT_MODEM_AP_RX` `21 → 22` в `ipa_data-v5.5.c`, пересобрали `ipa.ko` и добавили udev-правило `/etc/udev/rules.d/99-cerro-ipa-pm.rules` (`power/control=on` для `3f40000.ipa`). Итог: **0% потерь пакетов (пинг 77 мс до 8.8.8.8), HTTPS/HTTP2, автосинхронизация времени по NTP через 4G и чистый `systemctl reboot`**.
- **Авто-восстановление SIM (`cerro-modem-init.sh`):** После жёсткой перезагрузки SIM в слоте 1 иногда падала в старый 2G-режим `icc` (`Num apps: 0`). Добавили автоматический перезапуск питания слота (`uim-sim-power-off=1` → `uim-sim-power-on=1`) до старта `ModemManager` — теперь `uicc` (USIM) поднимается стабильно.

### 3. Стереодинамики, разговорный динамик и микрофон AMIC1 (`SM8650-CERRO-tplg-sd1-mic.bin` + UCM2)
- **Динамики:** Установили прошивку усилителей AW88261 (`aw882xx_acf.bin`), топологию SD1 и симлинк UCM2 (`Nubia-Z60Ultra-cerro.conf → SM8650-CERRO.conf`), получив стереодинамики (`Music`) и разговорный динамик на левом канале (`Earpiece`).
- **Микрофон — причина №1 (топология):** Базовая топология SD1 направляла `MultiMedia2 Capture` на `TERTIARY_MI2S_TX` (DAI 21), где на Z60U тишина. Мы пропатчили бинарную топологию AudioReach (`AR_TKN_DAI_INDEX 21 → 120`, `MODULE_ID_I2S_SOURCE 0x0700100B → MODULE_ID_CODEC_DMA_SOURCE 0x07001024`, `HW_IF_TYPE 6 → 1`, `HW_IF_IDX 2 → 4`, имена → `TX_CODEC_DMA_TX_3`), получив точное совпадение SHA256 `67a093d0...`.
- **Микрофон — причина №2 (UCM2 и LPASS v9.2):** После загрузки новой топологии запись выдавала только стартовый щелчок АЦП и дальше нули (`rms = 0.4`). Анализ `sound/soc/codecs/lpass-tx-macro.c` (`tx_audio_map_v9_2`) и перебор входов `TX SMIC MUX0` показали, что на SM8650 `LPASS v9.2` выход `ADC1_OUTPUT` (`TX SWR_INPUT0`) заведён на **`SWR_MIC0`** (а не `SWR_MIC4`, как на старых чипах). Исправили имена контролов (`ADC1_MIXER Switch`, `ADC1 Switch/Volume`, `TX_DEC0 Volume`), заменили `SWR_MIC4 → SWR_MIC0` и `ADC_LP → ADC_NORMAL`, подняли усиление (`ADC1 Volume 20`, `TX_DEC0 Volume 108`) — микрофон в PipeWire выдаёт чистый громкий сигнал (`rms ≈ 2024, peak ≈ 11676`).

### 4. USB-C OTG Dual-Role + exFAT/NTFS3 + зарядка
- **Проблема:** Узел `&usb_1` в `sm8650-nubia-cerro.dts` был жёстко зафиксирован в `dr_mode = "peripheral"`, из-за чего Type-C флешки не получали питание и не определялись.
- **Решение:** Перевели `&usb_1` в `dr_mode = "otg"`, `usb-role-switch`, `role-switch-default-mode = "peripheral"`, подключили `&usb_1_dwc3_hs` и `&usb_dp_qmpphy_out` к `pmic_glink` и собрали модули `exfat.ko` + `ntfs3.ko`. Проверено вживую с **Type-C флешкой на 120 ГБ** при сохранении обычной зарядки.

### 5. Доводка Arch Linux ARM, Phosh 0.59, жестов и UX
- **Прошивка rootfs и ext4 `orphan_file`:** Встроенный в AERA Recovery `e2fsck 1.46.6` не поддерживает новый флаг ext4 `FEATURE_C12` (`orphan_file`). Собрали 6 ГБ образ `archroot.img` с `mkfs.ext4 -O ^orphan_file`, прошили через ADB (~230 МБ/с) и расширили на все 51 ГБ через `resize2fs` уже внутри Arch.
- **`pacman` и обновление системы:** Включили `DisableSandbox` и `IgnorePkg = linux-aarch64` в `/etc/pacman.conf`, синхронизировали часы, инициализировали ключи `archlinuxarm` и выполнили полный `pacman -Syu` (устранив конфликт символов `glib2`/`gtk4`).
- **Экранная клавиатура:** Заменили устаревший `squeekboard` на нативную **`stevia 0.59`** (`screen-keyboard-enabled=true`, `ignore-hw-keyboards=true`).
- **Wi-Fi 7 и маршрутизация USB:** Извлекли `board.bin` для WCN7850 и убрали `Gateway=` из `10-usb0.network`, чтобы USB-сеть не перехватывала интернет у Wi-Fi и 4G LTE.
- **Яркость и режим Docked/Undocked:** Замаскировали `systemd-backlight@backlight:ae94000.dsi.0.service` (который сбрасывал яркость в `140`), добавили `cerro-brightness.service` (`2400`) и выставили `hostnamectl chassis tablet`, чтобы в шторке быстрых настроек Phosh оставалась кнопка переключения **Docked / Undocked**.
- **Жест «Назад» (`cerro-back-gesture.c`):** Работает от пользователя `alarm` (группа `input`), читает `/dev/input/event2`, опрашивает `org.gnome.Mutter.DisplayConfig` для адаптации краёв экрана под портретную и альбомную ориентацию, сначала закрывает клавиатуру Stevia (`sm.puri.OSK0.SetVisible false`), а затем отправляет «Назад» (`Alt+Left` / `XF86Back`).

### 6. Наработки по звуку в сотовых звонках (план на `v1.1`)
- Read-only извлекли родной `MTP_acdb_cal.acdb` из Android `super/vendor_a`, добавили мост `/dev/cerro_apm` в `snd-q6apm.ko` и `voice_bypass` в `q6apm-lpass-dais.ko`.
- Удалось успешно провести `OPEN → CONNECT → SET_CFG (VCPM VSID + TX_DEV_PP_CHANNEL_INFO + 19 параметров ACDB) → PREPARE → START → STOP → CLOSE` с кодом `AR_EOK (0)` на всех голосовых субграфах SM8650 `VOICE_CALL_RX/TX` с локом `AW88261` на голосовой I2S.
- Чтение `VCPM_PARAM_ID_ACTIVE_CAL_KEYS` через `APM_CMD_GET_CFG` во время живого звонка вернуло `AR_ENOTREADY (0x13)` — это доказало, что ADSP `VCPM` требует DMA-маппинг таблицы `VCCD` (`VCPM_PARAM_ID_CAL_TABLE`). Вынесли это в релиз `v1.1`, чтобы в `v1.0` звук PipeWire, микрофон и VoIP-звонки оставались 100% стабильными.

</details>

---

## Подробная инструкция по установке (на базе AERA Recovery)

### Что понадобится
- Разблокированный загрузчик на **Nubia Z60 Ultra (`NX721J`)**
- Установленный **[AERA Recovery](https://github.com/param0/aera-cerro-build)** в `recovery_a`
- **[Nubia-Z60-Ultra-UEFI](https://github.com/param0/Nubia-Z60-Ultra-UEFI/releases)** (`boot-uefi-cerro.img`)
- Файлы из **[Релизов](https://github.com/param0/Nubia-Z60-Ultra-ArchLinuxARM/releases)**:
  - **Рекомендуемый вариант (полностью готовая система, ~1.53 ГБ):** `cerro-archlinux-phosh-v1.0.0.tar.zst`, `Image`, `sm8650-nubia-cerro.dtb`, `install-cerro-arch.sh`
  - **Ручная установка с нуля:** `Image`, `sm8650-nubia-cerro.dtb`, `modules-7.2.0-rc5-cerro-arch.tar.gz`, `cerro-arch-extras.tar.gz` и официальный [ArchLinuxARM-aarch64-latest.tar.gz](http://os.archlinuxarm.org/os/ArchLinuxARM-aarch64-latest.tar.gz)

---

### Быстрая установка (рекомендуется — готовый полный архив через AERA Recovery)

После выполнения **Шага 1 (Разделение разделов `esp` + `archroot`)** ниже, скачайте из **[Релизов](https://github.com/param0/Nubia-Z60-Ultra-ArchLinuxARM/releases)** в одну папку на ПК файлы `cerro-archlinux-phosh-v1.0.0.tar.zst`, `Image`, `sm8650-nubia-cerro.dtb` и `install-cerro-arch.sh`, загрузите телефон в **AERA Recovery**, подключите по USB-C и выполните:

```bash
chmod +x install-cerro-arch.sh
./install-cerro-arch.sh cerro-archlinux-phosh-v1.0.0.tar.zst
```

Скрипт сам соберёт `archroot.img`, смонтирует `esp`, сохранит бэкапы Android `boot_a` и AERA `recovery_a`, установит `systemd-boot` + `Image` + `sm8650-nubia-cerro.dtb` и прошьёт по ADB (~230 МБ/с) уже полностью настроенный **Arch Linux ARM + Phosh 0.59 + Stevia + 120 Гц + 4G LTE + звук/микрофон + OTG + жесты**.

Затем прошейте `boot-uefi-cerro.img` в `boot_a`, загрузитесь в **Arch Linux** и расширьте корневой раздел «на лету»:
```bash
sudo resize2fs /dev/disk/by-partlabel/archroot
```
- **Данные для входа по умолчанию:** пользователь `alarm`, пароль `0000` (пароль `root`: `root`). Обязательно смените пароли после первого входа!

---

### Шаг 1: Разделение разделов (`esp` + `archroot`) через AERA Recovery

> **Внимание:** уменьшение `userdata` потребует её переформатирования — **обязательно сохраните все личные данные Android!**

1. Загрузите телефон в **AERA Recovery** и подключите по USB-C к ПК.
2. Посмотрите текущую таблицу разделов `/dev/block/sda` через ADB:
   ```bash
   adb shell "sgdisk --print /dev/block/sda"
   ```
3. Уменьшите раздел `userdata` (`sda12`), освободив в конце `sda` около 52 ГБ (512 МБ под `esp` + ~51 ГБ под `archroot`), и создайте два новых GPT-раздела:
   - **`esp`** (`sda13`, 512 МБ, тип `EF00` EFI System Partition, имя `esp`)
   - **`archroot`** (`sda14`, 50+ ГБ, тип `8300` Linux filesystem, имя `archroot`)
   ```bash
   # Форматирование ESP в FAT32 и archroot в ext4
   adb shell "mkfs.vfat -F 32 -n ESP /dev/block/by-name/esp"
   adb shell "mke2fs -t ext4 -L archroot /dev/block/by-name/archroot"
   ```

---

### Шаг 2: Монтирование ESP и настройка тройной загрузки (`systemd-boot` + Android + AERA Recovery)

В **AERA Recovery** по ADB:
```bash
adb shell "mkdir -p /tmp/esp && mount /dev/block/by-name/esp /tmp/esp"
adb shell "mkdir -p /tmp/esp/EFI/linux /tmp/esp/EFI/android /tmp/esp/EFI/recovery /tmp/esp/loader/entries"

# Копируем стоковый Android boot_a и AERA recovery_a на ESP для тройной загрузки
adb shell "dd if=/dev/block/by-name/boot_a of=/tmp/esp/EFI/android/boot.img bs=4M"
adb shell "dd if=/dev/block/by-name/recovery_a of=/tmp/esp/EFI/recovery/recovery.img bs=4M"

# Копируем ядро Linux, DTB и конфиги systemd-boot
adb push Image /tmp/esp/EFI/linux/Image
adb push sm8650-nubia-cerro.dtb /tmp/esp/EFI/linux/sm8650-nubia-cerro.dtb
adb push system/systemd-boot/arch.conf /tmp/esp/loader/entries/arch.conf
adb push system/systemd-boot/loader.conf /tmp/esp/loader/loader.conf
```
*(Бинарник загрузчика `systemd-bootaa64.efi` скопируем в `/tmp/esp/EFI/linux/bootaa64.efi` на Шаге 3.)*

---

### Шаг 3: Сборка образа Arch Linux ARM и прошивка через AERA Recovery ADB

Чтобы не упираться в watchdog режима UEFI Mass Storage, собираем образ `archroot.img` на ПК и заливаем через ADB в AERA Recovery на скорости ~230 МБ/с:

```bash
# На ПК с Linux:
truncate -s 6G archroot.img
mkfs.ext4 -O ^orphan_file -L archroot archroot.img
mkdir -p /tmp/cerro-root
sudo mount -o loop archroot.img /tmp/cerro-root

# Распаковываем базовый Arch Linux ARM + наши модули ядра и конфиги
sudo bsdtar -xpf ArchLinuxARM-aarch64-latest.tar.gz -C /tmp/cerro-root
sudo tar -xzf modules-7.2.0-rc5-cerro-arch.tar.gz -C /tmp/cerro-root
sudo tar -xzf cerro-arch-extras.tar.gz -C /tmp/cerro-root/root/

# Достаём systemd-bootaa64.efi для ESP
cp /tmp/cerro-root/usr/lib/systemd/boot/efi/systemd-bootaa64.efi ./bootaa64.efi

# Отключаем песочницу pacman (нужно на mainline) и запрещаем перезапись нашего ядра
sudo sed -i 's/^#DisableSandbox/DisableSandbox/; s/^#IgnorePkg.*/IgnorePkg = linux-aarch64/' /tmp/cerro-root/etc/pacman.conf

# Прописываем монтирование ESP и modem_a в fstab
echo "PARTLABEL=esp /boot/efi vfat defaults,umask=0077 0 2" | sudo tee -a /tmp/cerro-root/etc/fstab
echo "PARTLABEL=modem_a /mnt/modem_a vfat ro,nofail 0 0" | sudo tee -a /tmp/cerro-root/etc/fstab

sudo umount /tmp/cerro-root

# Заливаем bootaa64.efi на ESP и прошиваем archroot.img через AERA Recovery ADB
adb push bootaa64.efi /tmp/esp/EFI/linux/bootaa64.efi
adb shell "umount /tmp/esp"
adb push archroot.img /tmp/archroot.img
adb shell "dd if=/tmp/archroot.img of=/dev/block/by-name/archroot bs=4M && sync && rm /tmp/archroot.img"
```

Теперь прошейте **`boot-uefi-cerro.img`** из **[Nubia-Z60-Ultra-UEFI](https://github.com/param0/Nubia-Z60-Ultra-UEFI/releases)** в `boot_a` и перезагрузите телефон!

---

### Шаг 4: Первичная настройка внутри Arch Linux ARM

1. Выберите **Arch Linux** в меню UEFI. *(Если экран чёрный при первом старте — один раз нажмите кнопку питания выкл/вкл.)*
2. Расширьте корневой раздел на все ~51 ГБ «на лету»:
   ```bash
   sudo resize2fs /dev/disk/by-partlabel/archroot
   ```
3. Инициализируйте ключи `pacman` и поставьте Phosh + Stevia + пакеты модема и звука:
   ```bash
   sudo pacman-key --init && sudo pacman-key --populate archlinuxarm
   sudo pacman -Syu
   sudo pacman -S phosh phoc stevia gnome-console gnome-control-center \
     networkmanager modemmanager libqmi pipewire pipewire-alsa pipewire-pulse \
     wireplumber alsa-ucm-conf alsa-utils wtype
   ```
4. Скопируйте прошивки Qualcomm (`adsp*`, `cdsp*`, `modem*`, `ipa_fws*`, `battmgr.jsn`, `aw882xx_acf.bin`, `board.bin` для WCN7850) из разделов `modem_a` / `dsp_a` / `vendor_a` вашего телефона в `/lib/firmware/qcom/sm8650/` и `/lib/firmware/ath12k/WCN7850/hw2.0/`.
5. Установите нашу аудио-топологию, UCM2, демон жеста «Назад» и systemd-юниты из `/root/` (`cerro-arch-extras.tar.gz`):
   ```bash
   sudo cp /root/audio/SM8650-CERRO-tplg-sd1-mic.bin /lib/firmware/qcom/sm8650/SM8650-CERRO-tplg.bin
   sudo mkdir -p /usr/share/alsa/ucm2/Qualcomm/sm8650/CERRO /usr/share/alsa/ucm2/conf.d/SM8650-CERRO
   sudo cp /root/audio/ucm2/*.conf /usr/share/alsa/ucm2/Qualcomm/sm8650/CERRO/
   sudo cp /root/audio/ucm2/*.conf /usr/share/alsa/ucm2/conf.d/SM8650-CERRO/
   sudo ln -sf SM8650-CERRO.conf /usr/share/alsa/ucm2/conf.d/sm8650/Nubia-Z60Ultra-cerro.conf
   sudo cp /root/audio/cerro-audio-route.sh /usr/local/bin/cerro-audio-route

   gcc -O2 /root/gestures/cerro-back-gesture.c -o /usr/local/bin/cerro-back-gesture
   sudo cp /root/system/systemd/*.sh /usr/local/sbin/
   sudo cp /root/system/systemd/*.service /etc/systemd/system/
   sudo cp /root/system/udev/99-cerro-ipa-pm.rules /etc/udev/rules.d/
   sudo cp /root/system/phoc/phoc.ini /etc/phosh/phoc.ini

   sudo hostnamectl chassis tablet
   sudo systemctl mask systemd-backlight@backlight:ae94000.dsi.0.service
   sudo systemctl enable NetworkManager ModemManager phosh \
     cerro-modem-init cerro-brightness cerro-back-gesture
   ```

---

## Как собрать ядро самостоятельно из исходников

```bash
git clone --depth 1 --branch v7.2-rc5 https://git.kernel.org/pub/scm/linux/kernel/git/torvalds/linux.git linux-7.2
cd linux-7.2
git apply /path/to/Nubia-Z60-Ultra-ArchLinuxARM/kernel/cerro-linux-7.2.patch
cp /path/to/Nubia-Z60-Ultra-ArchLinuxARM/kernel/dts/*.dts arch/arm64/boot/dts/qcom/
cp /path/to/Nubia-Z60-Ultra-ArchLinuxARM/kernel/drivers/panel-raydium-rm692h0.c drivers/gpu/drm/panel/
cp /path/to/Nubia-Z60-Ultra-ArchLinuxARM/kernel/drivers/cerro-phy-seq.inc drivers/pci/controller/dwc/
cp /path/to/Nubia-Z60-Ultra-ArchLinuxARM/kernel/config-7.2.0-rc5-cerro-arch .config

make ARCH=arm64 LLVM=1 -j$(nproc) Image modules qcom/sm8650-nubia-cerro.dtb
```

## Благодарности
- **[param0/Nubia-Z60-Ultra-UEFI](https://github.com/param0/Nubia-Z60-Ultra-UEFI/blob/main/README.ru.md)**
- [ycrrongos/LOA_Nubia_Z60U](https://github.com/ycrrongos/LOA_Nubia_Z60U) — база портирования mainline Linux на Nubia Z60 Ultra
- Сообщества Arch Linux ARM и Phosh / Mobian
- AERA Recovery
