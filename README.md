<div align="center">

<img src="native/icons/icon.png" width="120" alt="Oxigram logo">

# Oxigram

**A native Telegram desktop client in Rust that runs in a few dozen MB of RAM.**<br>
Rust talks MTProto directly and draws its own window. No TDLib, no Electron, no WebView, no Qt.

[![License: MIT](https://img.shields.io/badge/license-MIT-2a8cf0?style=flat-square)](LICENSE) [![Rust](https://img.shields.io/badge/Rust-grammers-dea584?style=flat-square&logo=rust&logoColor=white)](https://codeberg.org/Lonami/grammers) [![Slint](https://img.shields.io/badge/UI-Slint-2379f4?style=flat-square)](https://slint.dev) [![Platforms](https://img.shields.io/badge/platforms-Windows%20·%20Linux%20·%20macOS-0078d4?style=flat-square)](#install)

**English** · [Русский](README.ru.md)

<br><br>
<img src="docs/screenshot-webk.png" width="880" alt="Oxigram screenshot">
<br>
<sub>(Demo screenshot — Oxigram has no official Telegram channel; updates are only on GitHub.)</sub>

</div>

## Why

Official desktop clients keep a lot in memory: a big media cache, a whole UI
toolkit, sometimes a bundled browser. Oxigram keeps only what is on screen.
The network, the database and the window are one small Rust program: the
interface is drawn by [Slint](https://slint.dev)'s software renderer, so there
is no browser engine and no GPU driver in memory.

- **About 10–30 MB of RAM** with the window open (more while a photo or a video
  is open full-window, back down when it closes). The live figure is always in
  the window title.
- **A ~15 MB executable**, installers of about 7 MB.
- Pictures are decoded at the size they are drawn and dropped when you leave
  the chat; long chats keep only the rows on screen.

## Features

<table>
<tr>
<td width="50%" valign="top">

**💬 Chats**
- Chat folders as tabs (reorderable via right-click), Archive, pinned chats, pinned message banner
- Compact single-column mode for small screens and handhelds
- Hidden chats protected by a second passcode (Argon2id vault)
- Search across chats and inside one (`Ctrl+F`); open unread chats at the first unread message
- Mute, mark read/unread, archive, clear, leave, contacts, per-chat drafts
- Profile column with group members and shared media tabs (Photos, Files, Links…)
- Chat export (text-only, full with media, or HTML viewer) with incremental updates
- "Typing…" in the header and the chat list; Back/Forward with `Mouse 4` / `Mouse 5`

</td>
<td width="50%" valign="top">

**✉️ Messages**
- Replies, editing, forwarding, deleting, pinning, copy message link, multi-select
- Right-click Send menu: send without sound, schedule message (presets or custom time), send when online
- Rich formatting: `**bold**`, `__italic__`, `<u>underline</u>`, `||spoiler||`, `` `code` ``, fenced code blocks (with language), and collapsible quotes (`> ` / `>> `)
- Polls viewer and voting modal
- Bot Menu button, command list, and `/` autocomplete
- Channel post comments open as a dedicated discussion thread
- Group sender avatars, reactions (custom emoji too), read ticks, colour emoji without a GPU
- Emoji, sticker and GIF picker; scrollable and resizable message composer

</td>
</tr>
<tr>
<td valign="top">

**🖼️ Media**
- Photos and albums; full-window viewer with zoom, pan and arrow navigation
- Video & round video messages play inside the app (Windows 8+, macOS, Linux with GStreamer)
- Voice messages with waveform; music player with queue, volume and repeat (`.mp3`, `.m4a`, `.aac`, `.opus`, `.flac`, `.wav`, unplayable files fall back to a file card)
- Send files by button, `Ctrl+V` or drag and drop; albums, progress, cancel
- "Memory saver" switches for avatars, pictures, GIFs, stickers and custom emoji

</td>
<td valign="top">

**🖥️ Desktop**
- Telegram Web K theme by default (floating graphite panels, purple accent, doodle wallpaper, bubble tails); classic Dark and Light themes in Settings
- Default `0.90` scale and `Ctrl + wheel` UI zoom (`0.60–1.60`) across chats, list, menus and profile panel
- Auto-update check with a color-coded update badge by importance (`patch`, `major`, `critical`)
- Notifications (including incoming call alerts) respecting muted chats; "mute all" in the tray
- Tray mode, start with the system, portable mode (`portable` marker), one running copy
- Local passcode: data on disk encrypted (Argon2id, ChaCha20-Poly1305), auto-lock, `Ctrl+L`
- SOCKS5 and HTTP proxies, or the built-in WebSocket bypass (through Telegram Web's addresses, no server needed), set up before the API keys
- Keyboard first: `Ctrl+Tab`, `↑` to edit, `Ctrl+F`, `Esc`

</td>
</tr>
</table>

**Accounts:** add as many as you like in Settings; one is online at a
time, and switching restarts the app.

**Not yet:** MTProto proxies, animated (Lottie) stickers, calls,
stories, recording voice messages, secret chats.

## Install

Installers are attached to the [releases](https://github.com/Timon2306/oxigram/releases):

| File | System |
|---|---|
| `oxigram-windows-x64-…-setup.exe` | Windows 10/11, 64-bit |
| `oxigram-windows-x86-…-setup.exe` | Windows 10/11, 32-bit |
| `oxigram-windows-arm64-…-setup.exe` | Windows 11 on ARM |
| `oxigram-windows-*-portable.zip` | Windows portable archive (`portable` marker keeps data in the folder) |
| `oxigram-linux-x64-….deb` | Ubuntu 20.04+, Debian 11+, Mint (x64) |
| `oxigram-linux-arm64-….deb` | Ubuntu 20.04+, Debian 11+ (ARM64) |
| `oxigram-linux-x64-….AppImage` / `…arm64….AppImage` | other distributions (`glibc 2.31+`) |
| `oxigram-linux-x64-portable.tar.gz` / `…arm64-portable.tar.gz` | Linux portable archive |
| `oxigram-macos-apple-silicon-….dmg` | Mac with M1/M2/M3/M4 (macOS 11+) |
| `oxigram-macos-intel-….dmg` | Mac with Intel (macOS 10.13 High Sierra+) |
| `nix run github:Timon2306/oxigram` | NixOS / Nix (`x86_64-linux`, `aarch64-linux`) |

The builds are not code-signed. On Windows, if SmartScreen warns, choose
**More info → Run anyway**. On macOS, right-click Oxigram → **Open** the
first time.

## Getting started

Oxigram ships **without** an `api_id` / `api_hash`; you bring your own.

1. Sign in at <https://my.telegram.org> → **API development tools**.
2. Create an application (any name) and copy `api_id` and `api_hash`.
3. Start Oxigram, paste them, sign in with your phone number.

Where Telegram is blocked, first open **Set up proxy** on the first screen
(the keys can only be checked by connecting): turn on **Bypass blocking
(WebSocket)**, which needs no server, or enter a SOCKS5 or HTTP proxy.

The keys and the session are stored only on your computer and are sent nowhere
except Telegram's servers.

## Build from source

You need [Rust](https://rustup.rs) (stable).

```sh
git clone https://github.com/Timon2306/oxigram
cd oxigram
cargo run --release -p oxigram-native
```

On Linux install the development packages first (Debian/Ubuntu names):

```sh
sudo apt install build-essential pkg-config libxkbcommon-dev libwayland-dev \
  libfontconfig1-dev libgtk-3-dev libayatana-appindicator3-dev \
  libdbus-1-dev libasound2-dev libssl-dev
# video inside the app: also libgstreamer1.0-dev libgstreamer-plugins-base1.0-dev,
# then build with --features gstreamer
```

Installers are made with [cargo-packager](https://github.com/crabnebula-dev/cargo-packager)
(`cargo install cargo-packager --locked`, then `cargo packager --release` in
`native/`). The GitHub workflow `.github/workflows/release.yml` builds all of
them; it only runs when started by hand.

<details>
<summary><b>Tests and project layout</b></summary>

<br>

```sh
cargo test -p oxigram-core -p oxigram-native   # unit tests
cargo test -- --ignored                        # also talks to Telegram's servers
```

```
core/src/            the backend (no UI inside)
  tg.rs              connection lifecycle, login, proxy
  chats.rs           dialogs, history, profiles, folders, media downloads
  actions.rs         pin, archive, react, edit, forward, delete, send files,
                     search, contacts
  updates.rs         live updates, notifications, the event stream
  proxy.rs           proxy settings and the connection check
  proxy_http.rs      HTTP CONNECT through a local SOCKS5 bridge
  proxy_ws.rs        WebSocket bypass (Telegram Web's wss addresses)
  markup.rs          markdown/entities: bold, italic, underline, code, quotes
  media.rs           attachment detection, MIME/extension audio matching, thumbs
  store/             local SQLite: the session and the chat cache
  vault.rs           Argon2id + ChaCha20-Poly1305 encryption for passcode & hidden chats
  update.rs          GitHub release check, importance level, SHA-256 verification
  mem.rs             process memory measurement (window title)
native/              the app: Slint window and its Rust side
  ui/app.slint       the whole interface (Web K, Dark and Light themes)
  ui/pattern-webk.svg  doodle wallpaper for the default Web K theme
  src/main.rs        start-up, chat list, history
  src/pictures.rs    pictures, albums, zoom/pan viewer
  src/video/         video playback per system (Media Foundation,
                     AVFoundation, GStreamer)
  src/audio.rs       voice messages and music (queue, volume, repeat)
  src/bot_menu.rs    bot Menu button, command list and / autocomplete
  src/export.rs      chat export (text, full, HTML viewer) with incremental updates
  src/hidden.rs      hidden chats vault protected by a second passcode
  src/polls.rs       poll viewer and voting modal
  src/profile.rs     profile column, group members, shared media tabs
  src/sending.rs     sending files
  src/pinned.rs      pinned message banner
  src/picker.rs      emoji, sticker and GIF picker
  src/update.rs      update banner and installer download
  src/…              reactions, search, folders, context_menu, links, tray, proxy…
  vendor/            Slint's software renderer with colour emoji
flake.nix            NixOS / Nix package and devShell
```

Up to version 0.1 Oxigram drew its window with a WebView (Tauri + Svelte); since 0.2 it is fully native.

</details>

## Translations

The interface is in English, Russian and Ukrainian; it follows the system's
language, or the choice in **Settings → General → Language**, and switches
at once.

To add a language:

1. Copy `native/translations/ru/LC_MESSAGES/oxigram-native.po` to
   `native/translations/<code>/LC_MESSAGES/oxigram-native.po` (`<code>` is
   the language's code: `de`, `pl`, `kk`…).
2. Set `Language:` and `Plural-Forms:` in its header (see the
   [gettext list](https://www.gnu.org/software/gettext/manual/html_node/Plural-forms.html)),
   then put your translation in every `msgstr` (keep `{}` and `{n}`).
   [Poedit](https://poedit.net) opens the file as it is.
3. Add the language to `LANGUAGES` and `resolve` in `native/src/i18n.rs` and
   the plural rule to `plural_index`.
4. `cargo test -p oxigram-native i18n` checks that every text is translated;
   then open an issue with the translation file.

## Playing fair

Oxigram is an unofficial client built on the Telegram API and is not
affiliated with Telegram. It follows the
[API Terms of Service](https://core.telegram.org/api/terms): no "ghost mode",
no hidden read receipts or typing status, no keeping of deleted or
self-destructing messages.

## License

[MIT](LICENSE) © Timon2306

Use, change and share Oxigram freely, including in your own projects. The one
condition: keep the copyright notice from [LICENSE](LICENSE), crediting
Timon2306, in every copy and every project based on this code.

The interface is built with Slint under its Royalty-free license (Slint's
software renderer and core in `native/vendor/` carry the same licenses; see the
files there).

Colour country flags come from the "Twemoji Country Flags" font
([country-flag-emoji-polyfill](https://github.com/talkjs/country-flag-emoji-polyfill),
MIT) with art from [Twemoji](https://github.com/twitter/twemoji) under
[CC-BY 4.0](https://creativecommons.org/licenses/by/4.0/); see
`native/fonts/OxigramFlags-LICENSE.md`. Open Sans is under the SIL OFL.

<a href="https://slint.dev"><img src="https://raw.githubusercontent.com/slint-ui/slint/master/logo/MadeWithSlint-logo-whitebg.png" height="48" alt="Made with Slint"></a>
