<div align="center">

# DiskCare

**Обслуживание Windows в одном окне**

Очистка файлов, анализ накопителей, драйверы и персонализация интерфейса.

Настольное приложение на Rust для Windows x64.

[![Последний релиз](https://img.shields.io/github/v/release/Mextrim/DiskCare?label=Release&color=35cbb6)](https://github.com/Mextrim/DiskCare/releases/latest)
![Платформа](https://img.shields.io/badge/Windows-x64-2675bf)
![Язык](https://img.shields.io/badge/Rust-native-de7044)

[**⬇ Скачать DiskCare.exe**](https://github.com/Mextrim/DiskCare/releases/latest) · [Возможности](#возможности) · [Галерея](#галерея) · [Сборка](#сборка)

![DiskCare в оригинальной тёмной теме](docs/media/hero.png)

</div>

## Возможности

| Раздел | Что умеет |
| --- | --- |
| 🧹 **Очистка** | Поиск временных файлов, кэшей NVIDIA, Adobe и VODKA, а также временных файлов на других дисках. Перед удалением можно проверить список. |
| 💽 **Дефрагментация** | Анализ накопителей и выборочная оптимизация подходящих HDD. Отдельная проверка и очистка Windows.old. |
| 🔎 **Анализ места** | Поиск крупных файлов и папок, чтобы понять, что занимает место. |
| 🧩 **Драйверы** | Поиск доступных обновлений через Windows Update и поддерживаемые источники производителей, скачивание и установка выбранных пакетов. Резервное копирование доступных установленных драйверов. |
| 📦 **Приложения** | Просмотр и удаление поддерживаемых приложений. Отключение и восстановление записей автозагрузки. |
| 🛡️ **Защита** | Просмотр состояния Microsoft Defender и временная пауза защиты при наличии необходимых прав и разрешений Windows. |
| 🎨 **Оформление** | Девять тем — тёмная и светлая DiskCare, OLED Black, Windows XP, Windows 98, Windows 7, Windows 10, GTA 6 и VODKA Orange. Настройка масштаба и анимации. |
| 📝 **Журнал** | История операций и результаты выполненных действий. |

## Галерея

<div align="center">
<img src="docs/media/tour.gif" alt="Анимированный обзор разделов и тем DiskCare" width="800">
</div>

<details>
<summary>Открыть скриншоты интерфейса</summary>
<br>
<p>
  <img src="docs/media/diskcare-dark.png" alt="DiskCare тёмная" width="49%">
  <img src="docs/media/diskcare-light.png" alt="DiskCare светлая" width="49%">
</p>
<p><img src="docs/media/oled.png" alt="OLED Black" width="98%"></p>
<p>
  <img src="docs/media/overview.png" alt="Центр управления" width="49%">
  <img src="docs/media/cleanup.png" alt="Категории очистки" width="49%">
</p>
<p>
  <img src="docs/media/disks.png" alt="Анализ накопителей" width="49%">
  <img src="docs/media/drivers.png" alt="Поиск драйверов" width="49%">
</p>
<p>
  <img src="docs/media/settings.png" alt="Настройки VODKA Orange" width="49%">
  <img src="docs/media/vodka.png" alt="Тема VODKA Orange" width="49%">
</p>
<p><img src="docs/media/gta.png" alt="Тема GTA 6" width="98%"></p>
</details>

Скриншоты сняты с интерфейса приложения. Анимация показывает последовательность экранов.

## Установка и запуск

1. Откройте [последний релиз](https://github.com/Mextrim/DiskCare/releases/latest).
2. Скачайте `DiskCare.exe` из раздела **Assets**.
3. Запустите файл. Для обновлений разместите его в папке, доступной вам для записи.

Для некоторых операций потребуются права администратора. Перед очисткой проверьте выбранные файлы и сохраните важные данные.

## Обновления

По умолчанию DiskCare проверяет [GitHub Releases](https://github.com/Mextrim/DiskCare/releases) при запуске и каждые 15 минут. Новая версия скачивается и устанавливается автоматически. Перезапуск ожидает завершения активных операций и закрытия окон подтверждения.

В **Настройки → О программе** доступна ручная проверка. Автообновления можно отключить в настройках. Перед заменой EXE приложение проверяет размер и SHA-256 по метаданным релиза GitHub и сохраняет предыдущую копию рядом с файлом.

Проверка SHA-256 подтверждает совпадение с файлом релиза. У EXE нет отдельной цифровой подписи издателя.

## Сборка

Нужны Rust с инструментами MSVC и Windows SDK с `rc.exe`.

```powershell
cargo test --locked
cargo build --release --locked
```

Готовый файл находится в `target/release/diskcare.exe`.

Для публикации измените версию в `Cargo.toml`, обновите `Cargo.lock` и отправьте тег вида `v2.42.0`, совпадающий с версией. [GitHub Actions](https://github.com/Mextrim/DiskCare/actions/workflows/release.yml) запустит тесты, соберёт EXE и создаст релиз.

## Безопасность

- Очистка удаляет выбранные файлы без корзины после подтверждения.
- Перед удалением Windows.old убедитесь, что откат к предыдущей версии Windows вам не нужен.
- Доступность драйверов зависит от устройства и источника. Проверяйте предложенный пакет перед установкой.
- Изменение защиты Microsoft Defender может быть заблокировано политиками Windows или защитой от подделки. Сторонними антивирусами управляют через их собственный интерфейс.

## Благодарности

Значки используют [Font Awesome Free](https://fontawesome.com/). Лицензия шрифтов находится в [assets/fontawesome/LICENSE.txt](assets/fontawesome/LICENSE.txt).

Если DiskCare оказался полезен, поставьте ⭐ репозиторию или расскажите о найденной проблеме в [Issues](https://github.com/Mextrim/DiskCare/issues).
