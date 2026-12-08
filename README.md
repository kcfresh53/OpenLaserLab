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
| Edit | ⌘Z, ⇧⌘Z, ⌘C, ⌘X, ⌘V, ⌘D, Delete |
| Files | ⌘O import, ⌘E export G-code |
