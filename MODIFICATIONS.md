# Tech Advance Remote — Modifikationen an RustDesk

**Tech Advance Remote** ist eine modifizierte Version von [RustDesk](https://github.com/rustdesk/rustdesk),
lizenziert unter der **GNU Affero General Public License v3.0 (AGPL-3.0)** — siehe [`LICENCE`](LICENCE).

Dieses Repository ist der vollständige „Corresponding Source" im Sinne der AGPL-3.0 (§1) für die
verteilten Binaries des Clients „Tech Advance Remote".

## Basis
- Basierend auf dem `master`-Stand von `github.com/rustdesk/rustdesk` (RustDesk 1.4.9-Entwicklungszweig).
- Submodul `libs/hbb_common` auf Commit `f124c0a5d49a4a13381902124b65364ff28fa541`.

## Vorgenommene Änderungen
Ausschließlich Branding/Konfiguration — **keine** Änderungen am Protokoll, an der Verschlüsselung
oder an den Lizenzbedingungen:

| Datei | Änderung |
|-------|----------|
| `libs/hbb_common/src/config.rs` | `RENDEZVOUS_SERVERS` und `RS_PUB_KEY` werden zur Build-Zeit aus Umgebungsvariablen bezogen (Fallback = RustDesk-Standard); `APP_NAME` = „Tech-Advance-Remote" (ohne Leerzeichen — Voraussetzung für die Windows-Installation) |
| `flutter/windows/runner/Runner.rc` | Windows-exe-Metadaten (ProductName, FileDescription, CompanyName, Copyright) |
| `flutter/windows/runner/main.cpp` | Fallback-App-Name |
| `res/icon.ico`, `res/tray-icon.ico`, `res/icon.png`, `res/*.png`, `flutter/windows/runner/resources/app_icon.ico` | Icon-Dateien (eigenes Logo) |
| `flutter/assets/logo.png`, `flutter/assets/logo_dark.png` | Programm-Logo (hell/dunkel) |
| `libs/portable/build.rs` | Metadaten der portablen Packer-Hülle |
| `flutter/lib/desktop/pages/desktop_setting_page.dart` | Link auf diesen Quellcode im „Über"-Dialog (AGPL §13) |

## Build-Zeit-Konfiguration (Server/Key nicht im Quellcode)
Die konkrete Server-Adresse und der Public Key sind **Deployment-Konfiguration** und daher **nicht**
Teil dieses Quellcodes. Sie werden beim Kompilieren über zwei Umgebungsvariablen eingespeist; ohne sie
baut der Quellcode einen Standard-Client (RustDesk-Defaults):

| Env-Variable | Bedeutung |
|--------------|-----------|
| `TAR_RENDEZVOUS_SERVER` | Adresse des eigenen RustDesk-Servers (hbbs) |
| `TAR_RS_PUB_KEY` | zugehöriger Public Key |

## Build
Nativer Windows-x64-Build: Rust 1.75, Flutter 3.24.5, LLVM 15.0.6, vcpkg (x64-windows-static),
flutter_rust_bridge 1.80.1. Ablauf: Bridge-Codegen → `cargo build --release --features hwcodec,flutter --lib`
(mit gesetzten Env-Variablen oben) → `flutter build windows --release`. Details siehe
[`README.md`](README.md) (RustDesk-Original) und `AGENTS.md`.

## Marken
„RustDesk" ist ein Name/eine Marke des RustDesk-Projekts und wird in diesem gebrandeten Client nicht
als Produktname verwendet. Die AGPL-Lizenz- und Copyright-Hinweise von RustDesk bleiben erhalten.
