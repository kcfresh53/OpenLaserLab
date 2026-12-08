import type { Point } from "$lib/types/geometry";
import type { MachineProfile } from "$lib/types/machine";
import type { Viewport } from "./viewport.svelte";

export const RULER_SIZE_PX: number = 22;
const TICK_STEPS_MM: readonly number[] = [1, 2, 5, 10, 20, 50, 100];
const MIN_LABEL_SPACING_PX: number = 38;
const MIN_MINOR_SPACING_PX: number = 5;
const AXIS_LENGTH_PX: number = 34;

function strokeGrid(
  context: CanvasRenderingContext2D,
  view: Viewport,
  profile: MachineProfile,
  stepMm: number,
  color: string,
): void {
  const [left, bottom]: Point = view.toScreen(0, 0);
  const [right, top]: Point = view.toScreen(profile.bedWidthMm, profile.bedHeightMm);
  context.beginPath();
  for (let x: number = 0; x <= profile.bedWidthMm; x += stepMm) {
    const screenX: number = Math.round(view.toScreen(x, 0)[0]) + 0.5;
    context.moveTo(screenX, top);
    context.lineTo(screenX, bottom);
  }
  for (let y: number = 0; y <= profile.bedHeightMm; y += stepMm) {
    const screenY: number = Math.round(view.toScreen(0, y)[1]) + 0.5;
    context.moveTo(left, screenY);
    context.lineTo(right, screenY);
  }
  context.strokeStyle = color;
  context.lineWidth = 1;
  context.stroke();
}

function drawAxis(
  context: CanvasRenderingContext2D,
  from: Point,
  to: Point,
  color: string,
  label: string,
  labelAt: Point,
): void {
  context.beginPath();
  context.moveTo(from[0], from[1]);
  context.lineTo(to[0], to[1]);
  context.strokeStyle = color;
  context.lineWidth = 2.5;
  context.stroke();
  context.fillStyle = color;
  context.fillText(label, labelAt[0], labelAt[1]);
}

/** The work area at true scale: surface, millimetre grid, border and origin. */
export function drawBed(context: CanvasRenderingContext2D, view: Viewport, profile: MachineProfile): void {
  const [left, bottom]: Point = view.toScreen(0, 0);
  const [right, top]: Point = view.toScreen(profile.bedWidthMm, profile.bedHeightMm);

  context.fillStyle = "#2b2f33";
  context.fillRect(left, top, right - left, bottom - top);

  if (view.zoom >= MIN_MINOR_SPACING_PX) {
    strokeGrid(context, view, profile, 1, "#33383d");
  }
  strokeGrid(context, view, profile, 10, "#4a5157");

  context.strokeStyle = "#8b949c";
  context.lineWidth = 1.5;
  context.strokeRect(left, top, right - left, bottom - top);

  context.font = "600 11px system-ui";
  context.textAlign = "center";
  context.textBaseline = "middle";
  drawAxis(context, [left, bottom], [left + AXIS_LENGTH_PX, bottom], "#ff5c5c", "X", [left + AXIS_LENGTH_PX + 8, bottom]);
  drawAxis(context, [left, bottom], [left, bottom - AXIS_LENGTH_PX], "#4cd964", "Y", [left, bottom - AXIS_LENGTH_PX - 8]);

  context.fillStyle = "#8b949c";
  context.font = "12px system-ui";
  context.fillText(`${profile.bedWidthMm} × ${profile.bedHeightMm} mm`, (left + right) / 2, top - 12);
  context.fillText("FRONT", (left + right) / 2, bottom + 14);
}

/** Millimetre rulers pinned to the top and left edges of the canvas. */
export function drawRulers(context: CanvasRenderingContext2D, view: Viewport): void {
  const step: number =
    TICK_STEPS_MM.find((value: number): boolean => value * view.zoom >= MIN_LABEL_SPACING_PX) ?? 100;

  context.fillStyle = "#1c1f22";
  context.fillRect(0, 0, view.width, RULER_SIZE_PX);
  context.fillRect(0, 0, RULER_SIZE_PX, view.height);

  context.strokeStyle = "#5a6269";
  context.fillStyle = "#9aa3ab";
  context.lineWidth = 1;
  context.font = "10px system-ui";
  context.textAlign = "left";
  context.textBaseline = "top";

  const [minX, maxY]: Point = view.toMachine(RULER_SIZE_PX, RULER_SIZE_PX);
  const [maxX, minY]: Point = view.toMachine(view.width, view.height);

  context.beginPath();
  for (let x: number = Math.ceil(minX / step) * step; x <= maxX; x += step) {
    const screenX: number = Math.round(view.toScreen(x, 0)[0]) + 0.5;
    context.moveTo(screenX, RULER_SIZE_PX - 7);
    context.lineTo(screenX, RULER_SIZE_PX);
    context.fillText(String(x), screenX + 3, 4);
  }
  for (let y: number = Math.ceil(minY / step) * step; y <= maxY; y += step) {
    const screenY: number = Math.round(view.toScreen(0, y)[1]) + 0.5;
    context.moveTo(RULER_SIZE_PX - 7, screenY);
    context.lineTo(RULER_SIZE_PX, screenY);
    context.save();
    context.translate(4, screenY - 3);
    context.rotate(-Math.PI / 2);
    context.fillText(String(y), 0, 0);
    context.restore();
  }
  context.stroke();

  context.fillStyle = "#1c1f22";
  context.fillRect(0, 0, RULER_SIZE_PX, RULER_SIZE_PX);
}
