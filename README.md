<h1 align="center">Live2d Cubism Pro For Indie - 2D Character Animation Suite on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-1f6feb?style=flat" alt="Release 2026"></p>

<p align="center"><i>Live2d Cubism Pro For Indie - real-time rigging, physics simulation, PSD import, Live2D animation</i></p>

<p align="center"><img src="./assets/cover.png" alt="Live2d Cubism Pro For Indie on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">📀 Install Now</h2>

<p align="center">
  <a href="https://wesleyper3ira.github.io/live2d-cubism-pro-for-indie/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added deformer weight painting with brush falloff curves in the Model workspace, editable per vertex.
* Fixed a crash when reimporting a PSD whose layer group names contained trailing whitespace.
* Improved physics simulation bake times on models with more than 120 physics groups by roughly 18 percent.
* Removed the legacy mesh editor toolbar; all mesh editing now routes through the Deform tab.
* Updated the bundled PSD importer to handle 16-bit layered documents and clipped adjustment layers.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 5.2.0 | 2026-02-10 | Weight painting brush, faster physics bake, PSD importer update |
| 5.1.3 | 2026-01-22 | Vertex selection fix, undo stack memory trim, export dialog polish |
| 5.1.2 | 2025-12-18 | PSD group name crash fix, parameter keyframe snapping, preview sync |
| 5.1.1 | 2025-11-30 | Physics group duplication fix, canvas zoom limits, clipboard pasting |
| 5.1.0 | 2025-11-12 | Deform tab rework, multi-track timeline, mesh auto-weld, model updater |

## Core features

* Real-time rigging with live deformation preview on the canvas.
* Physics simulation for hair, clothing and accessories driven by parameter curves.
* Direct PSD import with layer hierarchy, masks and clipping groups preserved.
* Parameter and keyframe timeline with multi-track editing and curve interpolation.
* Deformer hierarchy supporting rotation, warp, path and weighted deformers.
* Mesh editing tools including auto-generate, weld and manual vertex adjustment.
* Export to cue sheet and runtime formats used by Live2D viewer applications.
* Model project files saved as .cmo3 with autosave and versioned backups.

## Migration from previous versions

Version 5.2 changes the model project format to .cmo3 revision 4, so projects saved in 5.2 cannot be opened by 5.1.x or earlier. The legacy mesh editor toolbar has been removed and its actions moved to the Deform tab, and physics settings that lived under the old Inspector panel now sit in the Physics tab. Parameter track colors reset to defaults once after the first launch of 5.2.

Before upgrading, open File > Export > Project Archive in your current version to write a .zip backup of each active model to a folder outside the install directory. After installing 5.2, run File > Import > Legacy Settings to bring over workspace layout, keyboard shortcuts and physics presets from the previous version; the importer reads the settings folder under %APPDATA%\Live2D\Cubism and leaves the original files in place.

## FAQ

### Can I open models built in Cubism 4?

Yes. Cubism 4 .cmo3 files open directly and are converted on save to the current revision. Keep a copy of the original if you need to return to 4.x.
​
### Does the physics bake run on the GPU?

No. Physics baking is CPU-bound and multithreaded. You can cap the worker thread count in Preferences > Performance to keep the machine responsive during long bakes.

### Why does my PSD import show fewer layers than expected?

Hidden layers, groups set to pass-through with no visible children, and smart objects are skipped by default. Enable Import hidden layers in the PSD import dialog to include them.

### Can I export without a runtime license file?

Export for preview and internal testing works without a license file. Shipping a build to end users requires the runtime license issued for your application ID.
​
## Notes

Live2D and Cubism are trademarks of Live2D Inc. This page describes the Windows desktop release of Live2D Cubism Pro For Indie and is published independently of Live2D Inc. Feature availability and file format behavior follow the official release notes for each version listed above.

<!-- m:06a8464183 -->

