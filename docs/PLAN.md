# OpenLaserLab plan

An offline replacement for CutLabX with an Orca Slicer style workflow: **Prepare → Preview → Device**.
No accounts, no cloud, no telemetry.

## What we know about the machine

Found by reading CutLabX 1.2.9 on disk (it was never run for this), its saved settings, and
retailer listings. **Nothing has been checked against the hardware yet.**

| Item | Finding | Source |
| --- | --- | --- |
| Work area | 80 × 80 mm | CutLabX `config.ini`, retailer listings (one listing says ~100 mm) |
| Laser | 5 W diode, listed max speed 5000 mm/min | retailer listings |
| Command set | GRBL 1.1 style G-code. Grbl_ESP32 style board | `$H $X $J= $$ $I`, `Grbl `, `ALARM`, `error:`, `[MSG:Using machine` in the binary |
| USB | Serial through a WCH CH340 bridge (vendor `0x1a86`), 115200 baud | CH340 driver guide and port matching in the app, `115200` |
| WiFi | HTTP `/command?commandText=…`, WebSocket on port 81, `/upload` of G-code files | ESP3D style URLs in the binary |
| Job shape | `G90 G21 M3 S0 M8` or `M4 M8`, `G0 … S0`, `G1 X… S… F…`, ends `M9, G1 S0, M5, G90, G0 X0 Y0, M2` | literals in the binary |
| Realtime | `?` status, `!` hold, `~` resume, `0x18` reset | literals in the binary |

The CutLabX manual describes no model list: it says any G-code machine works. It also confirms the
default origin is the lower left corner, and that its "preview" traces the job with the laser at 4 %.

### Machine profiles

| Profile | Work area | Source |
| --- | --- | --- |
| CloudRay Mini BM1 5W | 80 × 80 mm | Confirmed by the owner |
| Wainlux K8 | 130 × 130 mm | Public listings |
| Genmitsu Kiosk | 100 × 100 mm | Public listings |
| Genmitsu Kintix | 200 × 100 mm | Public listings. Sold as a galvo hybrid, so treat as doubtful |
| Custom GRBL machine | editable | |

CutLabX also recognises boards named `C1_V04`, `C1 Ultra` and `Z8-…`, whose sizes are unknown. Use
the custom profile; the Device tab can copy the size from the board's `$130/$131`.

### To confirm on hardware

1. Connect, and read the console: board name (`$I`), `$30`, `$32`, `$130/$131`.
2. Home, then jog: where is the origin, and which way is +Y?
3. Frame a small job with the laser off, then with the 1 % dot.
4. Burn a 10 mm square at low power on scrap and measure it.
5. CutLabX also sends a small Z move (`G0 Z7`, `G0 Z-7`) around some jobs. Purpose unknown. We do
   not copy it unless the hardware shows it is needed.

## Architecture

```
Svelte UI  ──typed IPC (src/lib/api/backend.ts)──  Rust core
  canvas, panels, project state                      import, geometry, toolpaths, G-code, device
```

Rust owns everything that decides what the laser does. The UI only displays and edits.

Units are millimetres with Y up (machine convention) everywhere. Only the canvas flips Y.

| Area | Choice | Why |
| --- | --- | --- |
| App shell | SvelteKit in SPA mode (`adapter-static`) | Already scaffolded, standard for Tauri |
| Bed rendering | Canvas 2D, own small renderer | Few objects on an 80 mm bed, exact control, no dependency. Move the Preview tab to WebGL only if large fills are slow |
| UI state | Svelte 5 runes in store classes, immutable updates | Built in, typed, cheap with large geometry, makes undo easy |
| SVG import | `usvg` + `kurbo` (Rust) | Resolves units, transforms and text. Curves flattened to 0.02 mm |
| Image import | `image` crate | EXIF rotation, PNG/JPEG/BMP/GIF/WebP |
| DXF import | `dxf` crate | Lines, arcs, circles, ellipses, polylines, splines, blocks. Text and dimensions are skipped |
| Text | Built as SVG, outlined by `usvg` with system fonts | One pipeline for all vectors, stays editable |
| Image tracing | Own marching squares and simplify | Small and enough for logos |
| Project files | JSON `.olp`, images embedded, recovery copy in app data | Self-contained, survives moving the source files |
| Toolpaths and G-code | Own Rust module | Small, testable, and the part we most need to control |
| Serial | `serialport` crate on a dedicated thread | Mature, cross platform. Character counting streaming |
| WiFi | Telnet (port 23), else HTTP `/command` with WebSocket replies on 81, behind the `Transport` trait | Telnet is a plain stream. The fallback is what CutLabX uses. The trait is also how tests simulate a board |
| Bluetooth | Serial ports macOS creates for paired devices | No BLE support: we do not know the board offers it |
| Rust/TS types | Hand mirrored in `src/lib/types` | Small surface. Switch to generated bindings if it drifts |
| Typing rule | `tsc --strict` plus ESLint `typedef` and `explicit-function-return-type` | Enforces explicit types |

## Milestones

1. **Workspace (done).** True scale bed with rulers, panels, SVG and image import, operations.
2. **Toolpaths and Preview (done).** Line, fill and image (dither, threshold, grayscale), burn
   order, `.gcode` export, preview with travel moves, scrub slider and time estimate.
3. **Device over USB (built, not yet tried on a machine).** Port detection, console, home, jog,
   origin, framing, streaming with progress, pause and stop. Tested against a simulated board.
4. **Editing (done).** Move, rotate and scale gizmo, multi selection, undo and redo, clipboard.
5. **Feature parity (done).** Projects, text, shapes, DXF, tracing, mirroring, scan angle,
   overscan, materials, test grid, running G-code files, WiFi.

Not planned unless wanted: rotary attachment, camera, AI and cloud features, `.cutlabx` files.

Untried on hardware: everything WiFi (tested only against pretend boards on this computer),
Bluetooth, and the WiFi setup commands (`$Sta/SSID=`, `$Sta/Password=`, `$Radio/Mode=STA`, `$System/Control=RESTART`) and reading the address from the restart messages.

## Safety rules, as implemented

- Nothing burns without Start followed by a confirmation.
- Jobs and framing are refused until the board reports laser mode (`$32=1`).
- Power is scaled to the board's own `$30`.
- Travel moves always carry `S0`. The framing dot is limited to 5 %.
- Stop (feed hold, then soft reset) is in the toolbar whenever a machine is connected.
- An error, alarm or reboot ends the job. So do disconnecting and quitting.
- Jobs outside the work area are refused. This assumes the machine is homed and no origin offset
  is set; the app cannot know where an unhomed head really is.
- Running a G-code file shows it first, refuses settings (`$`) commands, and refuses files that
  leave the work area. Its own power values are used as written.
- Dialogs keep a Stop button while a job runs, and quitting then asks first.
