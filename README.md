<h1 align="center">Character Creator 4 Pipeline - Rigged Character Export Tool for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat&labelColor=1f2328" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=1f2328" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=1f2328" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3178c6?style=flat&labelColor=1f2328" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-0a7ea4?style=flat&labelColor=1f2328" alt="Version v1.0"></p>

<p align="center"><i>Character Creator 4 Pipeline - CC4 character export, rigged FBX pipeline, animation asset transfer, game engine import</i></p>

<p align="center"><img src="./assets/cover.png" alt="Character Creator 4 Pipeline on Windows, reference page banner" width="100%"></p>

<h2 align="center">💻 Start the Installer</h2>

<p align="center">
  <a href="https://freepatch2.github.io/character-creator-4-pipeline/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## What's new in the latest release

* Added a batch export mode in the Pipeline menu that processes every selected CC4 project into FBX and glTF without opening each character individually.
* Fixed a rig mismatch that occurred when exporting characters with more than four skin weights per vertex to Unreal Engine 5 skeletons.
* Improved animation baking speed by roughly 35 percent on characters carrying more than 90 motion clips.
* Added support for CC4 4.5 project files and the new expression blend shape naming scheme introduced in that release.
* Removed the legacy COLLADA exporter, which had been superseded by the FBX and glTF paths since the 2025.4 release.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-18 | Batch export mode, Unreal skin weight fix, faster animation baking |
| 2026.1 | 2026-01-09 | CC4 4.5 project support, expression blend shape mapping, glTF texture packing |
| 2025.4 | 2025-11-21 | glTF exporter rewrite, skeleton preset import, reduced memory use on large scenes |
| 2025.3 | 2025-10-02 | Motion clip trimming, FBX unit scale option, fixed duplicate bone names |
| 2025.2 | 2025-08-14 | Multi-character scene export, progress dialog, Unity Humanoid avatar mapping |
​
## Core features
​
* Export rigged CC4 characters to FBX, glTF, and OBJ with skeleton and blend shape data intact.
* Map CC4 bone hierarchies onto Unreal Engine, Unity, and Godot skeleton presets.
* Transfer animation clips from CC4 motion libraries into engine ready take files.
* Batch process multiple characters and animation sets from a single queue.
* Preserve facial expression blend shapes and viseme channels through export.
* Preview exported assets inside the tool before writing files to disk.
* Store per engine export profiles that remember scale, axis, and naming settings.

## Migration from previous versions
​
Version 2026.2 drops the legacy COLLADA export path and moves all saved export profiles from the old `%APPDATA%\CC4Pipeline\profiles.xml` location into `%LOCALAPPDATA%\CC4Pipeline\profiles\`. Projects that referenced COLLADA output targets will need to be repointed at FBX or glTF, and any custom COLLADA naming rules are no longer read.

Before upgrading, open the Export Profiles window and use Export Profiles to File to write a backup of your current settings. After installing 2026.2, use Import Profiles to File to load that backup, then confirm each profile's output format, since COLLADA entries are skipped during import.

## FAQ

### Can I export a character with multiple outfits as separate assets?

Yes. Enable Split Outfits in the export profile and each outfit set is written as its own FBX or glTF file sharing the same skeleton.

### Does the pipeline handle CC4 motion clips that loop?

Looping clips are detected from the CC4 motion metadata and exported with matching start and end poses so the loop point holds in engine.

### Which Unreal Engine versions receive tested skeleton presets?

Presets ship for Unreal Engine 5.3 through 5.5. Older engine versions can still be targeted through a custom skeleton profile.

### Can exported blend shapes be reduced before writing files?

Yes. The Blend Shape panel lets you drop channels by name pattern or keep only the expressions used by your viseme set.

## Notes
​
Character Creator 4 is a product of Reallusion Inc. This pipeline is an independent export utility and is not affiliated with or endorsed by Reallusion. Unreal Engine is a trademark of Epic Games. Unity is a trademark of Unity Technologies. Godot is a trademark of the Godot Engine project.

<!-- m:d1ee2ff16d -->
