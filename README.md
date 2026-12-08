# OpenLaserLab

An offline, local-only workspace for small GRBL laser engravers, starting with the CloudRay Mini 5W.
Tauri 2, Svelte 5, TypeScript and Rust. The plan and what is known about the machine are in
[docs/PLAN.md](docs/PLAN.md).

```bash
npm install
```

```bash
npm run tauri dev
```

Checks:

```bash
npm run check && npm run lint && npm test
```

Code rule: every variable, parameter and return value is typed explicitly. `npm run lint` enforces
this for TypeScript and Svelte. Rust follows it by convention.

## Controls

| Action | How |
| --- | --- |
| Pan | two-finger scroll, Space + drag, or right/middle drag |
| Zoom, fit bed | pinch or ⌘ + scroll; `F` |
| Select | click; Shift + click adds; drag empty space for a box; ⌘A all |
| Tools | `V` select, `M` or `G` move, `R` rotate, `S` scale |
| While dragging | Shift: one axis (move), 15° steps (rotate), toggle proportions (scale). Option: scale from centre. Esc cancels |
| Nudge | arrows 1 mm, Shift 10 mm, Option 0.1 mm |
| Snapping | on by default; hold ⌘ while dragging to skip it |
| Add | `T` text; shapes and test grid in the left tool strip |
| Object menu | right-click; double-click edits text |
| Edit | ⌘Z, ⇧⌘Z, ⌘C, ⌘X, ⌘V, ⌘D, Delete |
| Files | ⌘N new, ⌘O open, ⌘S save, ⇧⌘S save as, ⌘I import, ⌘E export G-code |
| Help | `?` lists every shortcut |

On macOS the file, edit and view commands are also in the menu bar, with ⌘1, ⌘2 and ⌘3 for
Prepare, Preview and Device. Other systems use Ctrl and the buttons in the toolbar.

## What it does

- Import SVG, DXF and images, or drop them on the window. Add text and shapes in the app.
- Move, rotate, scale, mirror, align and snap. Trace an image into cut lines.
- Four operations (image, fill, line, cut) with speed, power, passes, line interval, scan angle,
  overscan and one or both directions. Save settings you like as materials.
- Material test grid: one square for every speed and power combination, labelled.
- Preview the toolpath with playback and a time estimate, then export G-code.
- Run over USB, a Bluetooth serial port or WiFi, including G-code files made elsewhere.
- WiFi setup: on the Device tab choose WiFi, then **Set up WiFi…**. It connects by USB, sends
  the network name and password, restarts the engraver and offers the address it reports.
- Projects are single `.olp` files with images embedded. Unsaved work is offered back after a quit
  or crash.

## App icon

Edit the [standalone SVG](src-tauri/icons/OpenLaserLab.svg) for the flat icon and the
[Icon Composer document](src-tauri/icons/OpenLaserLab.icon) for the layered macOS icon.
After editing the Mac icon, compile it with Xcode's asset catalog compiler from the repository root.

```bash
icon_output=$(mktemp -d)
xcrun actool src-tauri/icons/OpenLaserLab.icon --compile "$icon_output" \
  --platform macosx --minimum-deployment-target 10.13 --app-icon OpenLaserLab \
  --output-partial-info-plist "$icon_output/Info.plist"
cp "$icon_output/Assets.car" src-tauri/icons/Assets.car
cp "$icon_output/OpenLaserLab.icns" src-tauri/icons/icon.icns
```

Tauri bundles the asset catalog for Liquid Glass and the ICNS for older versions of macOS.
