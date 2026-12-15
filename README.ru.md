<p align="center"><img src="installer/ui/mark.png" width="66" alt=""></p>
<h1 align="center">wawity.</h1>
<p align="center">VPN-клиент для Windows. Выбирайте маршрут для каждого приложения.</p>
<p align="center"><a href="README.md">English</a> · <a href="https://github.com/Wawity/wawity-desktop/releases">Скачать</a> · <a href="https://wawity.lol/docs.html">Руководство</a> · <a href="CHANGELOG.md">Что изменилось в 0.5.0</a> · <a href="https://t.me/wawityvpn">Telegram</a></p>

![Подключение в стиле Developer: сервер, индикатор соединения и график трафика](public/preview-developer.webp)

Если браузеру нужен VPN, а игре важен прямой маршрут, Wawity позволяет настроить это на одном компьютере. Сетевое ядро — [sing-box](https://github.com/SagerNet/sing-box), виртуальный адаптер — Wintun. **Нужен свой сервер или подписка провайдера.**

## Первое подключение

1. Для **Windows 10/11 x64** выберите `WawitySetup-Desktop.exe` в [релизах](https://github.com/Wawity/wawity-desktop/releases). Для адаптера и брандмауэра нужны права администратора, для интерфейса — WebView2.
2. В разделе **Серверы** добавьте URL подписки или вставьте ссылки на серверы по одной на строку. Поддерживаются VLESS, VMess, Trojan, Shadowsocks, Hysteria 2 и TUIC. Для зашифрованных `happ://crypt…` запросите обычную ссылку у провайдера.
3. Выберите сервер и нажмите **Подключить**. При запуске виден текущий этап работы ядра. В Developer нажмите на адрес, чтобы скопировать его.

## Одно подключение, три интерфейса

| Wawity | Material | Developer |
| :---: | :---: | :---: |
| [![Wawity](public/preview-wawity.webp)](public/preview-wawity.webp) | [![Material](public/preview-material.webp)](public/preview-material.webp) | [![Developer](public/preview-developer.webp)](public/preview-developer.webp) |
| Кинематографичный фон и выбор вида статистики | Крупные кнопки и цветовые группы | Пиксельные флаги, график трафика и навигация с клавиатуры |

Переключение: **Настройки → Внешний вид**. На иллюстрациях показаны демонстрационные серверы и трафик. [Скачать Wawity 0.5.0](https://github.com/Wawity/wawity-desktop/releases/tag/0.5.0).

| Задача | Как сделать |
| --- | --- |
| Отправить игру напрямую | В «Сплит-туннеле» выберите «Исключения» и добавьте исполняемый файл. «Только список» работает наоборот. |
| Подобрать сервер | Отфильтруйте избранное, UDP или быстрые узлы. Для Multi-hop выберите разные вход и выход. |
| Подготовиться к обрыву | Настройте Kill Switch, защиту отдельных приложений и резервную цепочку. Always-On может блокировать интернет даже при выключенном VPN. |
| Сменить сервер поверх игры | Включите оверлей в разделе подключения. По умолчанию он вызывается через `Ctrl+Alt+O`; можно ограничить его одним приложением. |
| Найти настройку | `Ctrl+K` открывает поиск. В настройках Developer клавиши `1`–`6` выбирают раздел. |
| Восстановить сеть после сбоя | Проверьте Always-On. При необходимости используйте «Настройки → О приложении → Экстренное восстановление сети» либо `wawity repair` в CLI. |

## Сборка из исходников

Понадобятся Windows, Node.js с npm, Rust stable (MSVC), Visual Studio Build Tools с C++, Windows SDK и WebView2. Из корня проекта:

```powershell
npm ci
npm run tauri dev
```

```powershell
npm run tauri build -- --bundles none
cargo build --release -p wawity-cli
target\release\wawity.exe --help
cargo test -p wawity-core --lib
```

Для сборки установщика запустите `build.bat`: **1** — Desktop, **2** — CLI, **3** — оба. Скрипт упакует клиент вместе с `sing-box-x86_64.exe`, `wintun.dll` из `src-tauri/binaries/` и правилами `src-tauri/rulesets/*.srs`. Нужен `installer/payload/MicrosoftEdgeWebView2Setup.exe`. Результат появится в `dist-build/`. Отдельная сборка `installer/` использует уже существующий `app.zip`.

## Устройство проекта

| Каталог | Что внутри |
| --- | --- |
| [src](src) | Vue 3, Pinia, окна, визуальные стили и переводы RU/EN |
| [src-tauri](src-tauri/src) | Команды Tauri 1, трей, горячие клавиши и интеграция с Windows |
| [wawity-core](crates/wawity-core/src) | Подписки, конфигурация, процессы, DNS, TUN и брандмауэр |
| [wawity-cli](crates/wawity-cli/src) | CLI, интерактивная консоль и панель в терминале |
| [installer](installer) · [public](public) | Установщик и ресурсы клиента. [Сайт](https://github.com/Wawity/wawity.github.io) находится в отдельном репозитории. |
| [telemetry-relay](telemetry-relay) | Опциональный обработчик событий |

Desktop защищает сохранённые подписки через Windows DPAPI текущего пользователя. Это не распространяется автоматически на настройки и экспортированные файлы. Телеметрия по умолчанию отключена. Онлайн-геолокация, Discord и обновление подписки работают отдельно. При диагностике смотрите `%TEMP%\wawity_net.log` и `%TEMP%\wawity.log`; перед отправкой уберите личные данные.

Исходный код Wawity — [MIT](LICENSE). У сторонних компонентов свои лицензии.
