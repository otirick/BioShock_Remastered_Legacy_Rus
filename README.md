# BioShock Remastered / Legacy Edition — Russian Localization Patcher & Unified Installer

Исходный код единого установщика русификатора (текст, интерфейс и озвучка) и нативного патчера карт/видеороликов на Rust для **BioShock Remastered** и обновлённой версии **BioShock: Legacy Edition** (декабрь 2026).

> **Важно:** в репозитории хранится только исходный код патчера и скриптов сборки. Сами файлы перевода и озвучки не коммитятся в Git — готовый установщик выкладывается в раздел **Releases**.

---

## Какие проблемы *Legacy Edition* исправлены

После выхода обновления *BioShock: Legacy Edition* (декабрь 2026) старые установщики русификаторов текста (ZoG v1.35) и озвучки (Siberian Studio, 2016) начали вызывать вылеты при загрузке сохранений и карт:

1. **Вылет `0xc0000005` по смещению `BioshockHD.exe+0x0081049d` (интерфейс `.swf.gsc`)**
   - Старый установщик текста заменял 14 файлов `.swf` в `ContentBaked\pc\FlashMovies\`, но удалял предкомпилированный Scaleform-кэш `.swf.gsc` только для `fonts.swf`.
   - Для остальных 13 `.swf` (включая `HUDPC.swf`, `maps.swf`, `pausePC.swf` и др.) оставались несовместимые `.swf.gsc` от нового билда игры, из-за чего `gameswf` рассинхронизировался и падал.
   - **Решение:** установщик автоматически сохраняет в резервную копию и удаляет все 14 конфликтующих `.swf.gsc` (и возвращает их обратно при удалении).

2. **Вылет `0xc0000005` по смещению `BioshockHD.exe+0x0043a4a8` (озвучка `Maps\*_int.bsm`)**
   - Старый патчер `MAC.EXE` (2016) жёстко предполагал длину заголовка каждого объекта `USound` в `Maps\*_int.bsm` равной **28 байтам**.
   - В *Legacy Edition* у **1 719** звуковых объектов в 20 картах заголовок стал короче на 10 байт (**18 байт**). `MAC.EXE` писал смещения со сдвигом +10 байт и обнулял размер аудиоданных, вызывая разыменование `NULL` в `FWaveModInfo::ReadWaveInfo`.
   - **Решение:** написан новый нативный патчер [`bioshock_rus_patcher`](patcher/src/main.rs) на Rust (без внешних зависимостей), который динамически определяет реальную длину заголовка каждого `USound`, безопасно пересобирает все 20 `*_int.bsm` из дедуплицированного архива `voices.pak` (1 323 уникальные реплики -> 7 806 замен) и выполняет полную бинарную проверку перед атомарной записью на диск.

3. **Компактный патчинг видеороликов `BinkMovies\*.bik`**
   - Вместо хранения 660 МБ перекодированных видеофайлов `bioshock_rus_patcher` заменяет только русскую звуковую дорожку (`track 0`) в 17 роликах форматов Bink 1 (`BIKi`) и Bink 2 (`KB2j`) из `bink_audio.pak` (~10.6 МБ), оставляя оригинальный видеопоток нетронутым.

---

## Структура репозитория

- [`patcher/`](patcher/) — исходный код нативного патчера `bioshock_rus_patcher` (Rust, только `std`, без внешних крейтов):
  - `bioshock_rus_patcher patch-bsm <maps_dir> <voices.pak> [backup_dir]`
  - `bioshock_rus_patcher patch-bink <bink_dir> <bink_audio.pak> [backup_dir]`
- [`setup.iss`](setup.iss) — скрипт единого установщика **Inno Setup 6** (автопоиск Steam, выбор компонентов «Текст» / «Озвучка», резервное копирование и полный откат при удалении)
- [`Readme_rus.txt`](Readme_rus.txt) — информационный экран установщика и readme для пользователей
- [`build_assets.py`](build_assets.py) — вспомогательный скрипт для формирования `assets/`, `voices.pak` и `bink_audio.pak` из установленных ресурсов локализации

---

## Сборка из исходников

### Требования
- [Rust](https://rustup.rs/) (`cargo`, `rustc`)
- [Inno Setup 6](https://jrsoftware.org/isinfo.php) (`ISCC.exe`)
- Python 3.10+ (только для упаковки `assets/` через `build_assets.py`)

### Шаги сборки
1. Собрать нативный патчер на Rust:
   ```powershell
   cd patcher
   cargo build --release
   ```
   Итоговый бинарник появится в `patcher\target\release\bioshock_rus_patcher.exe`.

2. Подготовить папку `assets/` (из локализованной копии игры и бэкапа чистых английских `*_int.bsm`):
   ```powershell
   python build_assets.py --game-dir "<путь к локализованной игре>" --vanilla-maps-dir "<папка с чистыми *_int.bsm>"
   ```

3. Скомпилировать установщик через Inno Setup 6:
   ```powershell
   ISCC.exe setup.iss
   ```
   Готовый файл будет создан в `dist\BioShock_Remastered_Legacy_Rus_Full.exe`.

---

## Авторы и благодарности

- **Перевод текста и интерфейса (версия 1.35):** ZoG Forum Team ([zoneofgames.ru](https://www.zoneofgames.ru/)) — **LinkOFF, makc_ar, StiGMaT, alexxx744** (на базе официальной локализации 1С).
- **Русская озвучка и адаптация видеороликов:** официальная озвучка **1С** (2007), техническая адаптация под BioShock Remastered — **Siberian GRemlin** (`Siberian-Studio.RU`).
- **Адаптация под BioShock: Legacy Edition (декабрь 2026) и объединение в единый установщик:** нативный Rust-патчер `*_int.bsm` / `*.bik` и скрипт Inno Setup 6 из этого репозитория.
