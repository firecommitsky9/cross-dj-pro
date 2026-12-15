<h1 align="center">Cross DJ Pro - Dual Deck Mixing Software on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-44cc11?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-ff8c00?style=flat&labelColor=24292e" alt="Release 2026"></p>

<p align="center"><i>Cross DJ Pro - DJ mixing software, dual deck mixer, beat sync, live loop controls</i></p>

<p align="center"><img src="./assets/cover.png" alt="Cross DJ Pro on Windows, reference page banner" width="100%"></p>

<h2 align="center">📥 Install Now</h2>

<p align="center">
  <a href="https://firecommitsky9.github.io/cross-dj-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added waveform zoom presets to the Deck Options panel so cue points can be placed at sample-level detail.
* Fixed a bug where hot cue colors reverted to default after loading a track from an external drive.
* Improved beat grid analysis speed on long files, cutting detection time roughly in half for tracks over eight minutes.
* Added FLAC and AIFF export support in the recording panel for sets captured to disk.
* Removed the legacy single-deck skin, since the dual-deck layout is now the only supported view.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.1.2 | 2026-02-11 | Waveform zoom presets, faster beat grid analysis, FLAC export |
| 2026.1.1 | 2026-01-27 | Hot cue color fix, controller mapping refresh, crash fix on MIDI disconnect |
| 2026.1 | 2026-01-13 | New dual-deck layout, sample-accurate loops, redesigned EQ section |
| 2025.4.1 | 2025-11-19 | Looping stability fix, library scan speed, Opus playback |
| 2025.4 | 2025-10-22 | Four-deck mode, loop roll, cue point sync across decks |

## Core features

* Runs two virtual decks through a single beat-synced mixer with per-channel gain, three-band EQ, and crossfader curves.
* Detects BPM and builds beat grids automatically, with manual grid editing and nudge controls.
* Supports hot cue points, auto loops, and manual loop in and out points on both decks.
* Reads MP3, WAV, FLAC, OGG, AAC, and AIFF from local folders and connected drives.
* Records mixes to WAV or FLAC while playing, with adjustable input level and clipping indication.
* Maps MIDI controllers through the built-in controller editor and stores profiles per device.
* Keeps a searchable music library with smart playlists, tag editing, and waveform caching.

## Migration from previous versions

Version 2026.1 moves the library database to a new format to support the redesigned deck layout, so libraries created in 2025.x are converted on first launch and cannot be read by older builds afterward. The legacy single-deck skin was removed, and any custom key bindings tied to it are dropped. Recorded mixes and cue data are untouched.

Before upgrading, export your playlists from the old build and copy the Cross DJ Pro folder under `%APPDATA%` to a backup location. After installing 2026.1, let the library conversion finish, then re-import the exported playlists and re-map any controllers through the controller editor if your profile used the removed skin.

## FAQ

### Why did my hot cue colors reset after updating?

The cue metadata store was rewritten in 2026.1, and colors saved in the old store are reapplied on first library load. If a track shows defaults, re-open it in the deck and save the cue once to write the color to the new store.

### Can I keep recording a set while the library is scanning?

Yes. Library scanning runs on a background thread, and the recording panel writes straight to disk, so scanning does not interrupt an active recording or add dropouts.

### How do I move my controller mappings to another Windows machine?
​
Open the controller editor, select the profile, and use Export to write a mapping file. Copy that file to the new machine and use Import in the same editor window; the profile appears in the device list.
​
### Does the beat grid analysis handle tempo changes in a track?

Analysis detects a single constant tempo per file. For tracks with tempo changes, set the grid manually with the nudge and add grid point controls in the Deck Options panel.

## Notes

Cross DJ Pro is a product of Mixvibes. Windows is a trademark of Microsoft Corporation. Controller brand names and file format names mentioned here belong to their respective owners. Available features can differ between Cross DJ Pro releases and editions.

<!-- m:7231f7d5f2 -->

