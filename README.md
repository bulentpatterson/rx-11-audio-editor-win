<h1 align="center">RX 11 Audio Editor - Spectral Repair and Mastering Workstation for Windows 10/11</h1>

<p align="center"><i>RX 11 Audio Editor is a Windows application for audio restoration, spectral repair, and loudness-compliant mastering. It ships as a standalone editor with batch processing, module chains, and VST3/AU hosting for podcast and post-production work. This page documents the Windows build's behavior, module set, and configuration paths.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-166534?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1668b0?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2ea44f?style=flat" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="RX 11 Audio Editor on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://bulentpatterson.github.io/rx-11-audio-editor-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

RX 11 Audio Editor is a Windows desktop application that combines spectral editing, broadband noise reduction, and loudness metering in a single non-destructive document model. The Windows build runs as a 64-bit executable, renders waveform and spectrogram views from the same audio buffer, and applies processing through a chain of modules that can be previewed, reordered, and saved as presets. Batch processing accepts file lists or watch folders and writes output using the same module chain.

The application installs under `C:\Program Files\iZotope\RX 11 Audio Editor`, registers its VST3 plugin builds with the system plugin scan path, and stores per-user settings in the roaming and local AppData trees rather than the install directory. The user chooses audio device, buffer size, and plugin scan locations; the installer pre-configures the module defaults, the loudness target presets, and the spectral display color map.

## Capabilities

* Renders a combined waveform and spectrogram view with a selectable FFT size from 512 to 32768 samples per spectral frame.
* Applies spectral repair in attenuate, replace, and pattern modes across a time-frequency selection drawn directly on the spectrogram.
* Runs de-click, de-clip, de-hum, and de-crackle as separate modules with per-module bypass in the module chain.
* Writes loudness-normalized output against ITU-R BS.1770-4 and EBU R128 targets using the integrated Loudness module.
* Monitors batch jobs from a progress dialog that reports per-file elapsed time, output path, and module status.
* Exposes the module chain to other hosts through VST3 builds registered in the standard Windows VST3 folder.
* Saves and recalls processing chains as presets stored per user, with export and import of preset files.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 64-bit, version 1809 | Windows 11 64-bit, version 22H2 or later |
| CPU | 4-core x86-64, SSE4.2 | 8-core x86-64, AVX2 |
| RAM | 8 GB | 16 GB or more |
| GPU or network | DirectX 11 capable GPU, 1 GB VRAM | Discrete GPU, 4 GB VRAM |
| Storage | 2 GB free for install, plus working space for temp renders | SSD with 10 GB free for cache and batch output |
| Audio device | ASIO or WASAPI driver, 44.1 kHz | ASIO driver, 96 kHz, buffer 256 samples or lower |

## Mode Comparison

The editor exposes four processing modes that differ in how audio is rendered and how much of the document is affected per operation.

| Mode | Scope | Real-time preview | Typical CPU per module | Best for |
|------|-------|-------------------|------------------------|----------|
| Module chain | Whole file or selection | Yes, with bypass | 3 to 8 percent per active module | Dialogue cleanup and full-program mastering |
| Spectral repair | Time-frequency selection only | Yes, loop region | 5 to 15 percent during selection render | Isolated clicks, breaths, and tonal events |
| Batch processor | File list or watch folder | No, offline render | Scales with worker count | Podcast episode sets and episode archives |
| Plugin host | Single insert point | Depends on host buffer | Host-dependent | Using RX modules inside another DAW |

Pick module chain mode when the whole program needs the same treatment. Use spectral repair when only a short region is damaged and surrounding audio must stay untouched. Batch processing is the choice for multi-file jobs, and plugin hosting is for inserting individual RX modules into a separate editor.

## Configuration Reference

Per-user settings, presets, and caches are written to the following locations.

| Path | Purpose |
|------|---------|
| `%APPDATA%\iZotope\RX 11 Audio Editor\` | User presets, module chain settings, and window layout |
| `%LOCALAPPDATA%\iZotope\RX 11 Audio Editor\Cache\` | Spectrogram render cache and waveform peak files |
| `%LOCALAPPDATA%\iZotope\RX 11 Audio Editor\Logs\` | Session logs and batch job reports |
| `%PROGRAMDATA%\iZotope\RX 11 Audio Editor\` | Shared plugin scan database and loudness target definitions |
| `C:\Program Files\Common Files\VST3\iZotope\` | Installed VST3 plugin builds for external hosts |

## Everyday Usage

* Drag an audio file onto the editor window to open it, then draw a time-frequency selection on the spectrogram to isolate a click.
* Open the module chain panel and reorder modules by dragging their headers before running the preview loop.
* Start a batch job from the Batch Processor dialog by adding a folder and choosing an output preset.
* Compare processed and original audio by toggling the bypass button on the module chain toolbar during playback.

## FAQ

### Does RX 11 Audio Editor require an iLok USB key?

No. Activation uses the iZotope account-based authorization system, and the Windows build activates through the product portal without a physical dongle.

### Can I run the module chain on multiple files without opening each one?

Yes. The Batch Processor accepts a folder or file list and applies the current module chain to every file, writing outputs to a chosen destination folder.

### Does the editor resample audio internally?

The editor works at the file's native sample rate. Sample rate conversion happens only when a module or export setting explicitly requests it.

### Where does the plugin scan database live?

Plugin scanning writes its results to `%PROGRAMDATA%\iZotope\RX 11 Audio Editor\` and can be re-run from the Preferences dialog under the Plugins tab.

## Notes

RX 11 Audio Editor is a product of iZotope, Inc. Windows, VST3, ASIO, and WASAPI are referenced as platform or interface names and remain the property of their respective owners. This page documents observed behavior of the Windows build and is not an official iZotope publication.