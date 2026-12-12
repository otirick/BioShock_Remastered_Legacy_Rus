# BioShock Remastered / Legacy Edition — Russian Localization Installer

Лёгкий нативный GUI-установщик русификатора (~450 КБ, написан на чистом Rust + Win32 API без внешних зависимостей) для **BioShock Remastered** и обновлённой версии **BioShock: Legacy Edition** (декабрь 2026).

Установщик `bs1_rus_installer.exe` работает с внешней папкой ресурсов `data/` рядом с собой — ровно так, чтобы сам исполняемый файл весил менее 0.5 МБ, быстро пересобирался из открытых исходников и не требовал Inno Setup.

> **Важно:** в Git хранится только открытый исходный код установщика и скрипта упаковки. Готовый архив (`bs1_rus_installer.exe` + `data/`) распространяется через раздел **Releases**.

---

## Возможности установщика

- Автоматический поиск папки игры в Steam (реестр + `libraryfolders.vdf`) и выбор папки вручную («Обзор...»).
- Выбор компонентов галочками:
  - **Перевод текста и интерфейса** (ZoG Forum Team v1.35 + автоочистка `.swf.gsc`).
  - **Русская озвучка и видеоролики** (1С / Siberian Studio + корректный патчинг `Maps\*_int.bsm` и `BinkMovies\*.bik`).
  - **Резервная копия** для полного отката одной кнопкой **«Удалить (откат)»** прямо из этого же окна.
- Поддержка CLI-режима для автоматизации:
  ```powershell
  bs1_rus_installer.exe --install "D:\SteamLibrary\steamapps\common\BioShock Remastered"
  bs1_rus_installer.exe --uninstall "D:\SteamLibrary\steamapps\common\BioShock Remastered"
  ```

---

## Какие вылеты *Legacy Edition* исправлены

1. **Вылет `0xc0000005` (`BioshockHD.exe+0x0081049d`) при загрузке сохранений и открытии интерфейса**
   - При замене 14 локализованных `.swf` установщик автоматически сохраняет в бэкап и удаляет все 14 несовместимых предкомпилированных кэшей `.swf.gsc` (включая `HUDPC.swf.gsc`, `maps.swf.gsc`, `pausePC.swf.gsc`, `fonts.swf.gsc` и др.).

2. **Вылет `0xc0000005` (`BioshockHD.exe+0x0043a4a8`) при загрузке карт/сохранений с русской озвучкой**
   - Старый патчер `MAC.EXE` (2016) жёстко предполагал 28-байтный заголовок `USound` в `Maps\*_int.bsm`, но в *Legacy Edition* у **1 719** звуков заголовок стал **18-байтным**, из-за чего `MAC.EXE` портил пакеты.
   - Встроенный Rust-патчер динамически находит реальную границу заголовка каждого `USound`, подставляет реплики из дедуплицированного `voices.pak` (1 323 уникальные реплики -> 7 806 замен) и полностью валидирует каждый пересобранный `.bsm` до записи на диск.

3. **Компактный патчинг видеороликов `BinkMovies\*.bik`**
   - Заменяется только русская звуковая дорожка (`track 0`) в 17 роликах Bink 1 (`BIKi`) и Bink 2 (`KB2j`) из `bink_audio.pak` (~10.6 МБ вместо 660 МБ видео), видеопоток остаётся оригинальным.

---

## Сборка из исходников

### Требования
- [Rust](https://rustup.rs/) (`cargo`, `rustc`) — внешних крейтов нет, собирается полностью офлайн.

### Команда сборки
```powershell
cargo build --release
```
Готовый бинарник появится в `target\release\bs1_rus_installer.exe` (~450 КБ).

### Структура релиза (папка для распространения)
```text
BioShock_Remastered_Legacy_Rus/
├── bs1_rus_installer.exe   # сам установщик (~450 КБ)
├── README.txt
└── data/
    ├── text/
    │   └── ContentBaked/pc/
    │       ├── Localizedint.lbf
    │       └── FlashMovies/*.swf (14 файлов)
    └── voice/
        ├── voices.pak      # 1 323 дедуплицированных русских MP3 (~30.6 МБ)
        ├── bink_audio.pak  # русские дорожки track 0 для 17 роликов (~10.6 МБ)
        └── ContentBaked/pc/Sounds_Windows/streams_*_audio.fsb (10 файлов)
```

---

## Авторы и благодарности

- **Перевод текста и интерфейса (версия 1.35):** ZoG Forum Team ([zoneofgames.ru](https://www.zoneofgames.ru/)) — **LinkOFF, makc_ar, StiGMaT, alexxx744** (на базе официальной локализации 1С).
- **Русская озвучка и адаптация видеороликов:** официальная озвучка **1С** (2007), техническая адаптация под BioShock Remastered — **Siberian GRemlin** (`Siberian-Studio.RU`).
- **Адаптация под BioShock: Legacy Edition (декабрь 2026) и нативный Rust-установщик:** исходный код данного репозитория.
