<h1 align="center">Antares Throat - Vocal Pitch and Formant Shaper on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2ea44f?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-06b6d4?style=flat&labelColor=161b22" alt="Release 2026"></p>
​
<p align="center"><i>Antares Throat - vocal synthesis, pitch quantization, formant control, breath modulation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Antares Throat on Windows, reference page banner" width="100%"></p>

<h2 align="center">Windows Setup Button</h2>

<p align="center">
  <a href="https://romansantoso34.github.io/antares-throat/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* A vocal synthesis tool that detects pitch, formants, and breath modulation and quantizes them into editable curves.
* On day one you load a vocal clip, pick a target pitch grid, and shape the throat and breath response.
* After you press Render, the processed vocal lands in your output folder as a new audio file.

## First 3 clicks

1. Click File > Open Vocal and pick a WAV or AIFF clip from the browser.
2. Choose a scale from the Pitch Quantize dropdown, then click Analyze to map the detected pitch.
3. Click Render and choose a destination folder in the save dialog.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New vocal session |
| Ctrl+O | Open vocal file |
| Ctrl+S | Save session |
| Ctrl+R | Render processed vocal |
| Space | Play or stop preview |
| F5 | Re-run pitch analysis |
| F6 | Toggle formant overlay |
| Ctrl+Q | Toggle pitch quantization |
| Ctrl+B | Toggle breath modulation view |
| Ctrl+Z | Undo last edit |

## Next steps

* **Pitch grid presets** - Save your favorite scale and quantization settings as a reusable preset.
* **Formant curves** - Draw manual formant shifts on top of the detected values for character changes.
* **Batch rendering** - Queue several vocal takes and render them together with the same settings.
​
## FAQ

### Can I keep the original pitch and only adjust formants?
Yes. Disable pitch quantization with Ctrl+Q and edit the formant overlay only, leaving pitch untouched.

### What audio formats does the render output support?
Rendered vocals are written as WAV by default, with the sample rate and bit depth matched to the source clip.

### Does breath modulation affect the rendered file or just the preview?
Breath modulation is baked into the rendered file, so what you hear in preview is what lands in the output.
​
## Notes

Antares and Throat are trademarks of Antares Audio Technologies. This page describes the Windows application Antares Throat, and all product names belong to their respective owners.

<!-- m:7211bf8570 -->
