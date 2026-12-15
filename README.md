<p align="center"><img src="installer/ui/mark.png" width="66" alt=""></p>
<h1 align="center">wawity.</h1>
<p align="center">A Windows VPN client that lets you choose the route for each app.</p>
<p align="center"><a href="README.ru.md">По-русски</a> · <a href="https://github.com/Wawity/wawity-desktop/releases">Downloads</a> · <a href="https://wawity.lol/docs.html">Guide</a> · <a href="CHANGELOG.md">0.5.0 changes</a> · <a href="https://t.me/wawityvpn">Telegram</a></p>

![Developer home with the selected server, animated connector and two-way traffic history](public/preview-developer.webp)

**Bring your own subscription.** Wawity runs [sing-box](https://github.com/SagerNet/sing-box) through a Wintun adapter. Use the desktop app, a global overlay or the console client. Wawity doesn't sell access to servers.

## First connection

1. On **Windows 10/11 x64**, install `WawitySetup-Desktop.exe` from [Releases](https://github.com/Wawity/wawity-desktop/releases). Allow elevation for the adapter and Windows Firewall. The UI uses WebView2.
2. Open **Servers**, add your subscription URL or paste server links, one per line. The parser supports VLESS, VMess, Trojan, Shadowsocks, Hysteria 2 and TUIC. Encoded `happ://` links are supported; encrypted `happ://crypt…` links need a regular URL from the provider.
3. Pick a server and press **Connect**. The desktop app reports the engine's current step. Click the server address to copy it in Developer.

## Three views of the same session

| Wawity | Material | Developer |
| :---: | :---: | :---: |
| [![Wawity](public/preview-wawity.webp)](public/preview-wawity.webp) | [![Material](public/preview-material.webp)](public/preview-material.webp) | [![Developer](public/preview-developer.webp)](public/preview-developer.webp) |
| Cinematic background, configurable statistics | Large touch targets and tonal controls | Pixel flags, live traffic plot and keyboard navigation |

Switch in **Settings → Appearance**. The examples use a fictional server and simulated traffic. [Download Wawity 0.5.0](https://github.com/Wawity/wawity-desktop/releases/tag/0.5.0).

| Task | Where to look |
| --- | --- |
| Keep a game on the direct route | **Split tunnel → Exclude**. Add its executable. Use **Include** for the inverse: tunnel only matching traffic. |
| Compare nodes | Filter by favorites, UDP or latency. Select an entry and exit for multi-hop. |
| Control outages | Configure Kill Switch, Always-On, per-app protection and a fallback chain. Always-On can block traffic while disconnected. |
| Switch without leaving an app | Enable the overlay, optionally restrict it to one foreground app, then press `Ctrl+Alt+O` by default. |
| Find an option | `Ctrl+K` opens search. In Developer settings, `1`–`6` jump between sections. |
| Recover after an interrupted session | Check Always-On first. Use **Settings → About → Emergency network repair** or `wawity repair` if the CLI is installed. |

## Build on Windows

Install Node.js with npm, stable Rust (MSVC), Visual Studio C++ Build Tools, Windows SDK and WebView2. From the repository root:

```powershell
npm ci
npm run tauri dev
```

```powershell
# Release desktop executable and standalone CLI
npm run tauri build -- --bundles none
cargo build --release -p wawity-cli
target\release\wawity.exe --help
cargo test -p wawity-core --lib
```

For a distributable run `build.bat`: **1** Desktop, **2** CLI, **3** both. It packages the chosen binary with `src-tauri/binaries/{sing-box-x86_64.exe,wintun.dll}` and `src-tauri/rulesets/*.srs`, then builds the standalone Rust installer using `installer/payload/MicrosoftEdgeWebView2Setup.exe`. Look in `dist-build/`. Building `installer/` alone reuses the last staged ZIP.

## Source map

| Path | Responsibility |
| --- | --- |
| [src](src) | Vue 3, Pinia, EN/RU strings, desktop and popup interfaces |
| [src-tauri](src-tauri/src) | Tauri 1 commands, tray, global hotkeys, Windows integration |
| [wawity-core](crates/wawity-core/src) | Subscription parsing, config generation, process, DNS, TUN and firewall lifecycle |
| [wawity-cli](crates/wawity-cli/src) | Command line, interactive console and dashboard |
| [installer](installer) · [public](public) | Offline setup UI and client assets. The [website](https://github.com/Wawity/wawity.github.io) is maintained separately. |
| [telemetry-relay](telemetry-relay) | Optional event relay |

Desktop subscriptions are stored with Windows DPAPI for the current user. This does not encrypt every local setting or exported file. Telemetry is off by default. Online geolocation, Discord presence and provider refreshes are separate network features. For troubleshooting, review `%TEMP%\wawity_net.log` and `%TEMP%\wawity.log` locally; remove identifying details before sharing.

[MIT](LICENSE) for Wawity source. Bundled third-party components retain their own licenses.
