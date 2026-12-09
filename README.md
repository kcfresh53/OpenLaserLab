# OpenLaserLab

An offline workspace for small GRBL laser engravers, built as a replacement for CutLabX on the
CloudRay Mini BM1 5W. No account, no cloud, no telemetry. You work in three steps, much like a
3D printing slicer: **Prepare → Preview → Device**.

![Prepare tab: a sample tag on the 80 × 80 mm bed, with its objects and operations](docs/screenshots/prepare.jpg)

## What it does

**Prepare**
- A true-scale bed with rulers, in millimetres, with the origin at the front left.
- Import SVG, DXF and images, or drop them on the window. Add text and shapes in the app.
- Move, rotate, scale, mirror, align and snap. Undo, redo, copy and paste.
- Trace an image into cut lines.
- Four operations (image, fill, line, cut) with speed, power and passes. Fill and image add line
  interval and overscan, plus scan angle or dither options. Save settings you like as materials.
- Material test grid: one labelled square for every speed and power combination.

**Preview**
- The toolpath in burn order, with travel moves, playback and a time estimate.
- Export the job as G-code.

![Preview tab: toolpaths, travel moves, playback slider and job time](docs/screenshots/preview.jpg)

**Device**
- Connect over USB, a Bluetooth serial port or WiFi.
- Home, jog, set the origin, frame the job, then start, pause or stop it.
- Run G-code files made elsewhere, and send commands from the console.

![Device tab: connection, job controls, head movement and console](docs/screenshots/device.jpg)

Projects are single `.olp` files with images embedded. Unsaved work is offered back after a crash.

## Supported machines

| Profile | Work area |
| --- | --- |
| CloudRay Mini BM1 5W | 80 × 80 mm |
| Wainlux K8 | 130 × 130 mm |
| Genmitsu Kiosk | 100 × 100 mm |
| Genmitsu Kintix | 200 × 100 mm |
| Custom GRBL machine | editable |

Only the CloudRay size is confirmed. The others come from public listings and have not been tried.

## Install and run

The app is developed and tested on macOS. Windows and Linux have not been tried.

You need [Node.js](https://nodejs.org) and [Rust](https://rustup.rs), plus the
[Tauri prerequisites](https://tauri.app/start/prerequisites/) for your system (on macOS, the Xcode
command line tools).

```bash
npm install
```

Run it while developing:

```bash
npm run tauri dev
```

Or build the app, which lands in `src-tauri/target/release/bundle/`:

```bash
npm run tauri build
```

## Connecting the engraver

**USB.** Plug it in, switch it on, open the Device tab, pick the serial port and press **Connect**.
If no port appears, the machine may need the WCH CH340 driver.

**Bluetooth.** Pair it in your system settings first. It works only if the system then creates a
serial port for it.

**WiFi.** Choose **WiFi** on the Device tab, then **Set up WiFi…**. It connects by USB, sends your
2.4 GHz network name and password, restarts the engraver and offers the address it reports. After
that, enter the address and press **Connect**.

> WiFi, WiFi setup and Bluetooth have not been tested on a real machine yet.

## Safety

A laser can start fires and damage eyes. Wear the right eye protection and never leave a job
unattended.

- Nothing burns until you press **Start** and confirm.
- Jobs and framing are refused unless the board is in laser mode (`$32=1`).
- Jobs outside the work area are refused. Home the machine first, because the app cannot know where
  an unhomed head is.
- **Stop** stays in the toolbar while a machine is connected.
- Default speeds and powers are only starting points. Run a test grid on scrap for each material.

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
| Views (macOS) | ⌘1 Prepare, ⌘2 Preview, ⌘3 Device |
| Help | `?` lists the shortcuts |

On macOS these commands are also in the menu bar. On other systems use Ctrl in place of ⌘, and the
buttons in the toolbar.

## Development

Tauri 2, Svelte 5, TypeScript and Rust. The design and what is known about the machine are in
[docs/PLAN.md](docs/PLAN.md).

```bash
npm run check && npm run lint && npm test
```

Code rule: every variable, parameter and return value is typed explicitly. `npm run lint` enforces
this for TypeScript and Svelte. Rust follows it by convention.

### App icon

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
