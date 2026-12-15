<h1 align="center">Presonus Studio One 7 Prime - Multitrack DAW on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat&labelColor=555" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-2b8a3e?style=flat&labelColor=555" alt="Release v1.0"></p>

<p align="center"><i>Presonus Studio One 7 Prime - multitrack recording, MIDI sequencing, mix console, Windows DAW</i></p>

<p align="center"><img src="./assets/cover.png" alt="Presonus Studio One 7 Prime on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Install in One Click</h2>

<p align="center">
  <a href="https://labgr0up.github.io/presonus-studio-one-7-prime/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added per-clip gain envelopes and clip-level fades that draw directly on the event in the arrangement view.
* Fixed a crash when dragging a multi-instrument MIDI event onto a bus folder while the Mix console was closed.
* Improved audio device recovery so WASAPI and ASIO streams reacquire after a sleep or resume cycle without restarting Studio One.
* Reduced project save time on sessions over 200 tracks by skipping waveform peak regeneration for unchanged clips.
* Removed the legacy ReWire device from the external devices list; existing ReWire entries are migrated to plain MIDI devices on load.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 7.2.3 | 2026-02-18 | Clip gain envelopes, faster project saves, audio device recovery |
| 7.2.1 | 2025-12-09 | MIDI event drag fixes, peak cache rebuild, bus routing stability |
| 7.1.4 | 2025-10-21 | Console meter scaling, WASAPI latency presets, browser tag search |
| 7.1.2 | 2025-08-30 | Melodyne alignment fix, undo history depth, shortcut map import |
| 7.0.3 | 2025-06-11 | First 7.x maintenance build, project compatibility fixes, mixer fader taper |

## Core features
​
* Records multitrack audio and MIDI into one timeline with automatic take lanes.
* Edits clips with the Arrow, Range, Split, Eraser, and Paint tools, all keyboard assignable.
* Sequences MIDI through the pattern editor and the drum editor on the same track.
* Mixes through the console with insert chains, sends, and bus folders.
* Runs low latency audio through ASIO or WASAPI device drivers on Windows.
* Browses sounds, loops, and effects by tags in the built-in content browser.
* Corrects pitch and timing of audio clips with Melodyne integration.
* Exports mixes to WAV, AIFF, MP3, and FLAC, plus stem exports per channel.

## Migration from previous versions
​
Version 7 stores projects in the same `.song` container as earlier releases, but the default content and settings directories moved under `C:\Users\<name>\Documents\Studio One 7`. Third party VST3 and AAX paths are unchanged. Legacy ReWire entries in existing projects no longer appear in the external devices list and are replaced with plain MIDI devices, so reconfigure those routes if you depended on them.

Back up the `Studio One 6` folders in Documents and in `%APPDATA%\PreSonus` before you upgrade. Then install Studio One 7 Prime, launch it once, and use Options > Locations > Reset to re-scan the VST3 folder. Settings and keyboard maps can be imported from the previous version under Options > Keyboard Shortcuts > Load.

## FAQ

### How do I move a Studio One 6 project into version 7?

Open the `.song` file directly in Studio One 7 Prime. It loads in place; use File > Save As with a new name first if you want to keep the version 6 copy untouched.

### Why did my ReWire device disappear after upgrading?

ReWire hosting was removed in 7.0. The device stays on the list as a MIDI device only. Route that app through a virtual MIDI or audio loopback driver instead.

### Which audio drivers give the lowest latency on Windows?

ASIO through the interface vendor's driver is the lowest latency path. WASAPI exclusive mode is the fallback when no ASIO driver is installed.
​
### Can I keep version 6 installed alongside 7 Prime on the same PC?

Yes. Version 7 installs to a separate folder and uses its own Documents and settings locations. Do not open the same project in both at once.

## Notes

Studio One, Prime, PreSonus, and Melodyne are trademarks or registered trademarks of their respective owners, including PreSonus Audio Electronics, Inc. and Celemony Software GmbH. Other product and company names mentioned belong to their respective holders.

<!-- m:23f4c35a9f -->

