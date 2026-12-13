<h1 align="center">Redgiant Vfx King Pin Tracker - Feature Point Pinning Tool for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-2b8a3e?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026-e11d48?style=flat&labelColor=1f2328" alt="Version 2026"></p>

<p align="center"><i>Redgiant Vfx King Pin Tracker - pin tracker, camera motion solve, feature point tracking, footage stabilization</i></p>

<p align="center"><img src="./assets/cover.png" alt="Redgiant Vfx King Pin Tracker on Windows, reference page banner" width="100%"></p>

<h2 align="center">⬇️ Start the Installer</h2>

<p align="center">
  <a href="https://slowmoonforge6.github.io/redgiant-vfx-king-pin-tracker/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## In 60 seconds

* A Windows tracker for pinning feature points and solving camera motion on moving footage.
* On day one you load a clip, drop pins on key features, and let the tracker run.
* After the solve finishes you get per-frame point data and a camera motion result you can review and export.

## First 3 clicks

1. Click File > Open Clip and select the footage you want to track.
2. Click the Add Pin tool, then click each feature point in the viewer to pin it.
3. Press F9 or click Solve to start tracking and camera motion solving.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| Ctrl+N | New tracking session |
| Ctrl+O | Open footage |
| Ctrl+S | Save project |
| Ctrl+Shift+S | Save project as |
| Space | Play or pause playback |
| P | Select the Add Pin tool |
| F9 | Start solve |
| F10 | Stop tracking |
| Ctrl+Z | Undo last pin edit |
| Ctrl+Delete | Clear all pins on the current frame |

## Next steps

* **Export tracked data** - Save your per-frame point and camera motion results to a file for downstream use.
* **Tune tracker settings** - Adjust search window and match sensitivity for tricky, low-contrast footage.
* **Reuse a pin set** - Save a pinned configuration and apply it to a matching shot the next day.

## FAQ
​
### How many feature points should I pin per shot?
Start with six to ten well-spread points on high-contrast features, then add more only if the solve drifts.

### Why does my solve drift or fail on some frames?
Low texture, motion blur, or points leaving the frame cause drift. Re-pin clearer features and keep points visible longer.

### Can I track footage at a different frame rate than my project?
Yes, set the clip frame rate in the project panel before solving so tracker timing matches your sequence.
​
## Notes

Redgiant Vfx King Pin Tracker is a Windows application referenced here for onboarding only. Redgiant and related marks belong to their respective owners.

<!-- m:fb6e051589 -->

