## Custom Build (`feat/custom-builds`): Changelog & Downloads

> Rolling custom build maintained on [`oktavsm/zapfast`](https://github.com/oktavsm/zapfast/tree/feat/custom-builds) on top of upstream [`crmne/zapfast`](https://github.com/crmne/zapfast) (`v0.22.0` / `d5757f3`).

### Downloads (`custom-latest`)

- **Release page**: [ZapFast Custom Build (Latest)](https://github.com/oktavsm/zapfast/releases/tag/custom-latest)
- **Windows x86_64 Installer (Recommended)**: [`zapfast-custom-windows-x86_64.msi`](https://github.com/oktavsm/zapfast/releases/download/custom-latest/zapfast-custom-windows-x86_64.msi) (per-user install, adds Start Menu shortcut, no admin rights required; updates existing ZapFast installs in place while preserving chats and settings; quit ZapFast before running)
- **Windows x86_64 Portable**: [`zapfast-custom-windows-x86_64.zip`](https://github.com/oktavsm/zapfast/releases/download/custom-latest/zapfast-custom-windows-x86_64.zip)
- **Linux x86_64 Debian/Ubuntu Package (Recommended)**: [`zapfast-custom-linux-x86_64.deb`](https://github.com/oktavsm/zapfast/releases/download/custom-latest/zapfast-custom-linux-x86_64.deb) (Debian 12+ / Ubuntu 22.10+; upgrades existing `zapfast` `.deb` installs in place via `sudo apt install ./zapfast-custom-linux-x86_64.deb`)
- **Linux x86_64 Portable** (Debian 12+ / Ubuntu 22.10+ / Fedora 37+): [`zapfast-custom-linux-x86_64.tar.gz`](https://github.com/oktavsm/zapfast/releases/download/custom-latest/zapfast-custom-linux-x86_64.tar.gz)
- **Checksums**: [`SHA256SUMS.txt`](https://github.com/oktavsm/zapfast/releases/download/custom-latest/SHA256SUMS.txt)

### Included Features & Changelog

- **WhatsApp Communities tab & browsing** ([`crmne/zapfast#1196`](https://github.com/crmne/zapfast/pull/1196))
  - Dedicated **Communities** tab in the left rail (`Ctrl+Shift+3` on Linux/Windows, `Control+Shift+3` on macOS).
  - Announcements and linked subgroup overview with quick community switcher in conversation headers.
  - Community badges on chat cards, one-click join for unjoined subgroups, and local archive caching/sync.
- **WhatsApp Communities management** ([`crmne/zapfast#1253`](https://github.com/crmne/zapfast/pull/1253))
  - Create new communities (with optional description and General group), edit community name & description, link existing standalone groups you administer, and create or remove/unlink subgroups directly.
  - Polished single-row overview toolbar with right-aligned overflow menu (`Edit community info`, `Pin/Unpin`, `Refresh`, `Deactivate community`), collapse/expand community cards, and manual pin reordering.
  - Searchable community members modal with `Owner` / `Admin` badges, `Add members`, `Make community admin`, `Dismiss as admin`, and `Remove from community`.
- **Bidirectional WhatsApp Custom Lists & Labels sync** ([`crmne/zapfast#1343`](https://github.com/crmne/zapfast/pull/1343), closes `crmne/zapfast#371`)
  - Syncs WhatsApp Custom Lists and WhatsApp Business labels bidirectionally with ZapFast labels via app-state sync (`label_edit` and `label_jid`), with one-time initial snapshot recovery, offline outbound queue, and automatic adoption of existing local labels by name.
- **Expandable searchable group members view** ([`crmne/zapfast#1252`](https://github.com/crmne/zapfast/pull/1252))
  - **View all** entry in the group info panel opening a full searchable member list with accent-insensitive name search and formatted phone-number matching.
  - Full keyboard support (`Escape` to return to overview and visual-order tab navigation).
- **Toggleable chat-card label mini-pills** ([`crmne/zapfast#1195`](https://github.com/crmne/zapfast/pull/1195))
  - Compact colored label pills shown directly beneath the message preview on chat cards (with `+N` overflow badge), stacked cleanly alongside community badges when both apply.
  - Toggleable in **Settings > Chats > Show label badges in chat list**.
- **WhatsApp Audio Stickers (receive, play, auto-stop, forward, synced favorites, and send)** (built on [`crmne/zapfast#1168`](https://github.com/crmne/zapfast/pull/1168))
  - Displays incoming audio stickers with a top-left speaker badge, plays/stops sound at 1x speed in sync with sticker animation, autoplays in the large preview, and reclassifies previously unsupported archived audio stickers.
  - Automatically stops audio sticker sound when the sticker scrolls out of view, when switching/closing chats, or when navigating to another tab (without interrupting normal voice messages).
  - Preserves sound when forwarding audio stickers (including quote stripping and destination disappearing-message timers) and supports replying with audio stickers.
  - Syncs favorite audio stickers with your phone while preserving/recovering `.ogg` sound sidecars locally, shows a speaker badge on audio stickers in the sticker picker, and sends full audio stickers from Favorites, Recents, Received, and local packs.

---

<p align="center">
  <img src="docs/assets/images/logo.svg" alt="ZapFast logo" width="88" height="88">
</p>

<h1 align="center">ZapFast</h1>

<p align="center"><strong>WhatsApp, native and fast.</strong><br>A lightweight WhatsApp app for Linux, macOS, and Windows.</p>

<p align="center">
  <a href="https://zapfast.rocks/download/"><strong>Download</strong></a> ·
  <a href="https://zapfast.rocks/getting-started/">Getting started</a> ·
  <a href="https://zapfast.rocks/using-zapfast/">User guide</a> ·
  <a href="CONTRIBUTING.md">Contribute</a>
</p>

<p align="center">
  <a href="Cargo.toml"><img src="https://img.shields.io/badge/Built_with-Rust-00a884" alt="Built with Rust"></a>
  <a href="https://zapfast.rocks/download/"><img src="https://img.shields.io/badge/Linux_%C2%B7_macOS_%C2%B7_Windows-24292f" alt="Linux, macOS, and Windows"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-00a884" alt="MIT license"></a>
</p>

ZapFast is a WhatsApp client written in Rust with
[egui](https://www.egui.rs) and [fastframe](https://fastframe.dev), the
framework behind a family of native desktop apps. It links to your phone as a
companion device through
[whatsapp-rust](https://github.com/oxidezap/whatsapp-rust) and has no browser
engine. In our Linux test it opens in under a second and uses about 200 MB of
idle RAM, against 1.13 GB for WhatsApp Web.
[See the measurements](https://zapfast.rocks/benchmarks/).

The interface is available in English, Chinese (Simplified and Traditional),
Dutch, French, German, Indonesian, Italian, Javanese, Polish, Portuguese
(Brazil and Portugal), Russian, Spanish, Sundanese, and Turkish.

<picture>
  <source media="(prefers-color-scheme: light)" srcset="docs/screenshot-light.png">
  <img src="docs/screenshot.png" alt="ZapFast showing a conversation with an attachment, voice messages, reactions, a quoted reply, and a link preview">
</picture>

<details>
<summary><strong>Watch ZapFast in action</strong></summary>

https://github.com/user-attachments/assets/2bf86b54-45fc-4add-8de7-c426c3cdad9b

</details>

[Features](#your-chats-on-your-desktop) · [Install](#install) · [Link your phone](#link-your-phone) · [Help](#guides-and-help)

## Your chats, on your desktop

| Feature | What you can do |
|---|---|
| **Messages** | Send formatted text, replies, edits, reactions, forwards, pictures, files, stickers, GIFs, polls, and voice messages. |
| **Media in the chat** | Play voice messages, videos, round video messages, GIFs, and animated stickers in place. |
| **Your history** | Keep your chats in an encrypted archive on this computer, fetch older messages from your phone as you scroll, and export locally saved chat history as text or a ZIP with downloaded attachments. |
| **Several numbers** | Link more than one WhatsApp number and switch between them in one window. |
| **Desktop controls** | Use keyboard shortcuts, select and copy text across messages, and stay linked in the tray with notifications. |
| **Themes** | Choose light, dark, system appearance, or custom colours. On Omarchy, follow your desktop theme. |
| **Privacy** | Hide locked chats behind a code, or the whole window behind an app lock. Nothing goes to a server of ours. |

## Install

| Platform | Installation |
|---|---|
| **macOS** | `brew install --cask crmne/tap/zapfast`, or [download the Mac app](https://zapfast.rocks/download/#macos). |
| **Arch Linux** | `yay -S zapfast-bin` |
| **Windows** | Choose your build on the [Download page](https://zapfast.rocks/download/#windows). |
| **Other Linux** | Find Nix, AppImage, and other options on the [Download page](https://zapfast.rocks/download/#linux). |
| **From source** | Follow [Getting started](https://zapfast.rocks/getting-started/) for dependencies and commands. |

## Link your phone

1. Open ZapFast. It shows a QR code.
2. On your phone, open WhatsApp, then **Settings**, **Linked devices**,
   **Link a device**, and scan the code. Or click **Link with phone number**
   and enter the eight-character code on your phone.
3. Your recent chats arrive from the phone. Older messages follow as you
   scroll up.

The link survives restarts, and your phone does not need to stay online to
read what ZapFast has already stored. See
[Getting started](https://zapfast.rocks/getting-started/) for the full
walkthrough and [How it links](https://zapfast.rocks/how-it-links/) for the
details.

## Guides and help

The complete guide lives at **[zapfast.rocks](https://zapfast.rocks/)**.

| You want to… | Read |
|---|---|
| Know what ZapFast does and does not do yet | [What is ZapFast?](https://zapfast.rocks/what-is-zapfast/) |
| Link your phone or build from source | [Getting started](https://zapfast.rocks/getting-started/) |
| Learn messages, stickers, polls, and shortcuts | [Using ZapFast](https://zapfast.rocks/using-zapfast/) |
| Find settings, stored files, encryption, the app lock, and updates | [Settings and files](https://zapfast.rocks/settings-and-files/) |
| Make your own theme | [Making a theme](https://zapfast.rocks/themes/) |
| Understand what stays on this computer | [How it links](https://zapfast.rocks/how-it-links/) |
| Understand account risk | [Account safety](https://zapfast.rocks/what-is-zapfast/#account-safety) |
| Report a bug or propose a feature | Read [Contributing](CONTRIBUTING.md), then use the [issue forms](https://github.com/crmne/zapfast/issues/new/choose). |

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening an issue or pull
request. To look at the interface without a WhatsApp account, run:

```sh
cargo run --features demo -- --demo
```

[AGENTS.md](AGENTS.md) describes the architecture, [DEMO.md](DEMO.md) the
demo pages, screenshots, and recorded tours, and
[PACKAGING.md](PACKAGING.md) releases and packages.

Native notifications use Fastframe on Linux, macOS and Windows. ZapFast keeps
its account/chat routing, privacy settings, notification limits and sound
previews. Clicks open the announced message; reading a chat withdraws its
tracked notifications. OS permissions and notification presentation still apply.


## More native apps

**Want Spotify just as fast and native?** [Spotifast](https://spotifast.rocks)
is ZapFast's sibling. Both are built on
[fastframe](https://fastframe.dev).

## Acknowledgements

ZapFast uses [whatsapp-rust](https://github.com/oxidezap/whatsapp-rust),
[egui](https://www.egui.rs), [fastframe](https://fastframe.dev), the
[Inter](https://rsms.me/inter/) typeface and Noto Color Emoji (OFL), and
[Lucide](https://lucide.dev) icons (ISC), also used for the chat wallpaper
doodles. The notification sounds are [Pidgin](https://pidgin.im)'s, under the
GPL-2.0 (see `assets/sounds/`).

ZapFast is an unofficial client and is not affiliated with WhatsApp or Meta.
Using an unofficial client may be against WhatsApp's terms of service and
could get an account suspended. Use it at your own risk. WhatsApp is a
trademark of WhatsApp LLC.

Licensed under the [MIT License](LICENSE).

## Star history

<a href="https://www.star-history.com/?repos=crmne%2Fzapfast&amp;type=date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/chart?repos=crmne/zapfast&amp;type=date&amp;theme=dark">
    <img alt="ZapFast GitHub stars over time" src="https://api.star-history.com/chart?repos=crmne/zapfast&amp;type=date">
  </picture>
</a>
