## Custom Build (`feat/custom-builds`): Changelog & Downloads

> Rolling custom build maintained on [`oktavsm/zapfast`](https://github.com/oktavsm/zapfast/tree/feat/custom-builds) on top of upstream [`crmne/zapfast`](https://github.com/crmne/zapfast) (`v0.23.0` + `fe323fd`, including `zbus 5.19.1` security update `#1748`, Windows LocalCache unlock `#1753` & console-less ffmpeg `#1761`, `fastframe v0.21.0`, `whatsapp-rust 0.9.0`, pin/reorder/collapse communities `#1687`, live community subgroup rename `#1696`, view-once video sending, media caption editing `#1283`, delete contact `#1670`, keep starred messages on clear chat `#1713`, Linux desktop accent colour `#1683`, full RTL layout mirroring, `egui v0.38.0`, native audio stickers `#1429`, Updates/Status `#1332`, and Communities `#1196`).

### Downloads (`custom-latest`)

- **Release page**: [ZapFast Custom Build (Latest)](https://github.com/oktavsm/zapfast/releases/tag/custom-latest)
- **Windows x86_64 Installer (Recommended)**: [`zapfast-custom-windows-x86_64.msi`](https://github.com/oktavsm/zapfast/releases/download/custom-latest/zapfast-custom-windows-x86_64.msi) (per-user install, adds Start Menu shortcut, no admin rights required; updates existing ZapFast installs in place while preserving chats and settings; quit ZapFast before running)
- **Windows x86_64 Portable**: [`zapfast-custom-windows-x86_64.zip`](https://github.com/oktavsm/zapfast/releases/download/custom-latest/zapfast-custom-windows-x86_64.zip)
- **Linux x86_64 Debian/Ubuntu Package (Recommended)**: [`zapfast-custom-linux-x86_64.deb`](https://github.com/oktavsm/zapfast/releases/download/custom-latest/zapfast-custom-linux-x86_64.deb) (Debian 12+ / Ubuntu 22.10+; upgrades existing `zapfast` `.deb` installs in place via `sudo apt install ./zapfast-custom-linux-x86_64.deb`)
- **Linux x86_64 Portable** (Debian 12+ / Ubuntu 22.10+ / Fedora 37+): [`zapfast-custom-linux-x86_64.tar.gz`](https://github.com/oktavsm/zapfast/releases/download/custom-latest/zapfast-custom-linux-x86_64.tar.gz)
- **Checksums**: [`SHA256SUMS.txt`](https://github.com/oktavsm/zapfast/releases/download/custom-latest/SHA256SUMS.txt)

### Included Features & Changelog

#### Upstream PR & Patch Summary

| PR / Patch | Feature / Fix | Upstream Status |
| --- | --- | --- |
| [`crmne/zapfast#1196`](https://github.com/crmne/zapfast/pull/1196) | Dedicated **Communities** tab (`Ctrl+Shift+4`), Announcements & subgroup browsing, header switcher, and name-line community badges | **Landed in upstream `v0.22.0`** (`07f18d1`) |
| [`crmne/zapfast#1195`](https://github.com/crmne/zapfast/pull/1195) | Toggleable chat-card label mini-pills, `+N` overflow badge, configurable max pills (`Auto / 1 / 2 / 3`), and zero-clone single-pass pill rendering | Open · Approved · CI green (`v0.23.0`) |
| [`crmne/zapfast#1343`](https://github.com/crmne/zapfast/pull/1343) | Bidirectional WhatsApp Custom Lists & Business labels sync (`label_edit`, `label_jid`, `label_reordering`), global ON/OFF toggle, source badges, promote/reorder, fatal MAC-mismatch backoff, and zero idle SQLite polling | Open · Approved · CI green (`v0.23.0`) |
| [`crmne/zapfast#1687`](https://github.com/crmne/zapfast/pull/1687) | Communities split PR 1/6: pin, reorder, and collapse/expand communities with pin icon, keyboard-accessible chevron, and context menu | **Landed in upstream `v0.23.0`** (`4a70c31`, `2aa689e`) |
| [`crmne/zapfast#1695`](https://github.com/crmne/zapfast/pull/1695) | Communities split PR 2/6: create a new group inside a community via `new_group::Draft` (optional members, photo, unadded reporting, worker admin check) | Open · Refactored on `new_group::Draft` |
| [`crmne/zapfast#1696`](https://github.com/crmne/zapfast/pull/1696) | Communities split PR 3/6: live rename sync (landed) + link/unlink subgroups | **Rename landed in `v0.23.0`** (`d951a0c`) · Link/unlink draft |
| [`crmne/zapfast#1697`](https://github.com/crmne/zapfast/pull/1697), [`#1700`](https://github.com/crmne/zapfast/pull/1700) | Communities split PRs 4–5/6 (drafts): create/edit community info, searchable members modal & admin actions | Draft PRs (queued behind `#1695`) |
| [`crmne/zapfast#1702`](https://github.com/crmne/zapfast/pull/1702) | Community deactivation with confirmation dialog | Closed upstream · Kept in custom build |
| [`crmne/zapfast#1346`](https://github.com/crmne/zapfast/pull/1346) | Clickable & keyboard-accessible `<` and `>` horizontal scroll buttons on overflowing filter and label chip bars | Closed upstream · Kept in custom build |
| [`crmne/zapfast#1252`](https://github.com/crmne/zapfast/pull/1252) | Expandable searchable group members view (`View all`, searchable Members page, keyboard navigation) | **Closed (superseded by `93c270d` in `v0.22.1`)** |
| [`crmne/zapfast#1426`](https://github.com/crmne/zapfast/pull/1426) | Keep unlinked / newly added accounts on the QR login screen, 15s `Command::Unlink` timeout fallback, atomic `Archive::clear()`, and Windows `session.db` file-lock retry | **Landed in upstream `v0.22.2`** (`492f69b`) + custom Windows lock-retry hardening |
| [`crmne/zapfast#1168`](https://github.com/crmne/zapfast/pull/1168) / [`#1429`](https://github.com/crmne/zapfast/pull/1429) | Native audio stickers: playback at 1x speed, auto-stop, forwarding & replies, synced sound favorites, and sending | **Landed in upstream `v0.23.0-beta.1`** (`e271a83`) |
| [`feat/native-wa-features`](https://github.com/oktavsm/zapfast/tree/feat/native-wa-features) | Native WhatsApp features: E2EE **Scheduled Messages**, **View-Once** video (MP4) / voice note (PTT) / experimental view-once text, **HD Media** dual-upload receive (`Download HD`) & send toggle, **Group Events** (create/render/RSVP/decrypt), and **Status Viewers** (`status@broadcast` receipts + viewer popover) | Custom build (evaluating PR candidates) |
| Custom build optimizations | Optimistic instant pending bubble on send, batched `archive_message` SQLite writes, `messages_stickers_by_time` partial index, selected-first group member pickers, and no older-history sync on newly created groups | Custom build only |
| [`oxidezap/whatsapp-rust#2234`](https://github.com/oxidezap/whatsapp-rust/pull/2234) (for [`crmne/zapfast#1347`](https://github.com/crmne/zapfast/issues/1347)) | Fixes group sends failing with `code=400, text=bad-request` by switching cold identity bootstrap to WhatsApp Web's `<identity>` IQ and skipping refused members | **Landed on upstream `main`** (`824b12c` / `whatsapp-rust@8d17998`) |

#### Detailed Changelog

- **Upstream `main` sync (`v0.23.0` + `fe323fd`)**
  - Includes upstream `v0.23.0` plus post-release fixes through `fe323fd`: `zbus 5.19.1` security update (`#1748`), Windows AppData LocalCache archive unlock fix (`#1753`), console-less `ffmpeg` on Windows (`#1761`), Save as extension preservation (`#1762`), RTL custom title bar buttons (`#1742`), `fastframe v0.21.0`, and "Always" message pin duration, on top of full RTL mirroring, `egui v0.38.0`, native audio stickers with synced sound favorites (`#1429`), group invite links, message pinning, call log clearing, audio & video device selection (`#1214`), linking screen & unlink timeout fixes (`#1426`), Meta AI reply decryption recovery (`#1528`), call audio crackling fix (`#1598`), and Windows VC++-free builds (`#903`).
- **Native WhatsApp features (`feat/native-wa-features`)**
  - **Native Scheduled Messages**: Uses `whatsapp-rust`'s E2EE `client.scheduled()` API (`prepare` / `publish` / `unschedule`), conditional-reveal archive persistence, AB prop detection, and **Schedule message** composer tool dialog.
  - **View-Once Video, Voice Notes, and experimental View-Once Text**: Extends view-once sending beyond photos to MP4 videos, voice notes (PTT), and an experimental view-once text toggle (`ExtendedTextMessage.view_once`).
  - **HD Media (receive & send)**: Stores incoming `HD_IMAGE_DUAL_UPLOAD` / `HD_VIDEO_DUAL_UPLOAD` children with a **Download HD** action on media bubbles, plus an **HD** full-resolution toggle in the composer for staged photos.
  - **Group Events & Status Viewers**: Create events from the composer `+` menu, render event cards with Going / Maybe / Not going RSVP actions and response decryption via `client.events()`, and record `status@broadcast` read/played receipts into `status_views` with viewer counts and a viewer-list popover on the Updates page.
- **UI & worker performance optimizations**
  - Renders an optimistic `Delivery::Pending` bubble on `App::send_text` immediately before worker roundtrip, batches `archive_message` SQLite writes, skips unnecessary empty draft deletes, adds `messages_stickers_by_time` partial index, pins selected contacts to top in member pickers, skips older-history fetches on newly created groups, eliminates per-frame `HashSet` allocations in `communities_unread()`, and skips idle label polling.
- **WhatsApp Communities management** ([`#1687`](https://github.com/crmne/zapfast/pull/1687), [`#1695`](https://github.com/crmne/zapfast/pull/1695), [`#1696`](https://github.com/crmne/zapfast/pull/1696), [`#1697`](https://github.com/crmne/zapfast/pull/1697), [`#1700`](https://github.com/crmne/zapfast/pull/1700), [`#1702`](https://github.com/crmne/zapfast/pull/1702))
  - Create new communities (with optional description and General group), edit community name & description (with partial-update refresh & error reporting), link existing standalone groups you administer, and create or remove/unlink subgroups directly.
  - Integrated into upstream's flat row layout with pin/unpin, manual pin reordering, collapse/expand, single-row overview toolbar + overflow menu, and searchable community members modal (`Owner` / `Admin` badges, add/promote/demote/remove).
- **Bidirectional WhatsApp Custom Lists & Labels sync** ([`crmne/zapfast#1343`](https://github.com/crmne/zapfast/pull/1343), closes `crmne/zapfast#371`)
  - Syncs WhatsApp Custom Lists and WhatsApp Business labels bidirectionally with ZapFast labels via app-state sync (`label_edit`, `label_jid`, and `label_reordering`), with one-time initial snapshot recovery, offline outbound queue, and automatic adoption of existing local labels by name.
  - Global ON/OFF toggle in **Settings > Chats > Sync labels with WhatsApp Lists**, **WhatsApp** vs **Local** source badges, per-label sync toggle, promote, and up/down reordering.
- **Clickable horizontal scroll controls for chip bars** (custom build, formerly [`crmne/zapfast#1346`](https://github.com/crmne/zapfast/pull/1346))
  - Adds subtle `<` and `>` overlay scroll buttons to both the built-in filter chips row and the label chips row whenever chips overflow.
- **Toggleable chat-card label mini-pills** ([`crmne/zapfast#1195`](https://github.com/crmne/zapfast/pull/1195))
  - Compact colored label pills shown directly beneath the message preview on chat cards (with `+N` overflow badge), toggleable in **Settings > Chats > Show label badges in chat list** with configurable **Maximum label badges per chat** (`Auto`, `1`, `2`, `3`).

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
Arabic, Czech, Dutch, French, German, Hebrew, Indonesian, Italian, Javanese,
Polish, Portuguese (Brazil and Portugal), Russian, Spanish, Sundanese, Turkish,
and Ukrainian.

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

On Linux and macOS, run:

```sh
curl -fsSL https://zapfast.rocks/install | sh
```

On Linux it adds Plenty's signed package repository and installs ZapFast,
so it updates with your system; on a Mac it uses Homebrew. On Windows, run
the installer from the [Download page](https://zapfast.rocks/download/#windows).
If none of that fits, the Download page has
[every other way to install](https://zapfast.rocks/download/#if-the-installer-doesnt-work),
and [Getting started](https://zapfast.rocks/getting-started/) shows how to
build from source.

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
