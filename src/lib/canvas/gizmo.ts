// The transform handles: where they are, how they look, and what is under the cursor.
import type { Tool } from "$lib/stores/ui.svelte";
import type { Point } from "$lib/types/geometry";
import type { HandleDirection } from "./gestures";
import { rotate, type Frame } from "./transforms";
import type { Viewport } from "./viewport.svelte";

const HANDLE_PX: number = 9;
const GRAB_PX: number = 8;
const ROTATE_OFFSET_PX: number = 26;
const AXIS_PX: number = 56;
const ACCENT: string = "#12c9b0";

const DIRECTIONS: readonly HandleDirection[] = [
  { hx: -1, hy: -1 },
  { hx: 0, hy: -1 },
  { hx: 1, hy: -1 },
  { hx: -1, hy: 0 },
  { hx: 1, hy: 0 },
  { hx: -1, hy: 1 },
  { hx: 0, hy: 1 },
  { hx: 1, hy: 1 },
];

export type Handle =
  | ({ readonly kind: "scale" } & HandleDirection)
  | { readonly kind: "rotate" }
  | { readonly kind: "axis"; readonly axis: "x" | "y" };

function framePoint(view: Viewport, frame: Frame, x: number, y: number): Point {
  const [dx, dy]: Point = rotate(x, y, frame.rotationDeg);
  return view.toScreen(frame.x + dx, frame.y + dy);
}

function rotateKnob(view: Viewport, frame: Frame): Point {
  return framePoint(view, frame, 0, frame.height / 2 + ROTATE_OFFSET_PX / view.zoom);
}

function ringRadius(view: Viewport, frame: Frame): number {
  return (Math.hypot(frame.width, frame.height) / 2) * view.zoom + 12;
}

function near(a: Point, b: Point): boolean {
  return Math.hypot(a[0] - b[0], a[1] - b[1]) <= GRAB_PX;
}

export function hitHandle(view: Viewport, frame: Frame, tool: Tool, pointer: Point): Handle | null {
  if (tool === "move") {
    const [x, y]: Point = view.toScreen(frame.x, frame.y);
    const dx: number = pointer[0] - x;
    const dy: number = y - pointer[1];
    if (dx > 6 && dx < AXIS_PX + GRAB_PX && Math.abs(dy) <= GRAB_PX) {
      return { kind: "axis", axis: "x" };
    }
    if (dy > 6 && dy < AXIS_PX + GRAB_PX && Math.abs(dx) <= GRAB_PX) {
      return { kind: "axis", axis: "y" };
    }
    return null;
  }
  if (tool === "rotate") {
    const center: Point = view.toScreen(frame.x, frame.y);
    const distance: number = Math.hypot(pointer[0] - center[0], pointer[1] - center[1]);
    if (Math.abs(distance - ringRadius(view, frame)) <= GRAB_PX) {
      return { kind: "rotate" };
    }
    return null;
  }
  if (tool === "select" && near(pointer, rotateKnob(view, frame))) {
    return { kind: "rotate" };
  }
  for (const direction of DIRECTIONS) {
    const at: Point = framePoint(
      view,
      frame,
      (direction.hx * frame.width) / 2,
      (direction.hy * frame.height) / 2,
    );
    if (near(pointer, at)) {
      return { kind: "scale", ...direction };
    }
  }
  return null;
}

export function handleCursor(handle: Handle): string {
  switch (handle.kind) {
    case "rotate":
      return "grab";
    case "axis":
      return handle.axis === "x" ? "ew-resize" : "ns-resize";
    case "scale":
      if (handle.hx === 0) {
        return "ns-resize";
      }
      if (handle.hy === 0) {
        return "ew-resize";
      }
      return handle.hx === handle.hy ? "nesw-resize" : "nwse-resize";
  }
}

function square(context: CanvasRenderingContext2D, at: Point): void {
  context.fillRect(at[0] - HANDLE_PX / 2, at[1] - HANDLE_PX / 2, HANDLE_PX, HANDLE_PX);
  context.strokeRect(at[0] - HANDLE_PX / 2, at[1] - HANDLE_PX / 2, HANDLE_PX, HANDLE_PX);
}

function circle(context: CanvasRenderingContext2D, at: Point, radius: number): void {
  context.beginPath();
  context.arc(at[0], at[1], radius, 0, Math.PI * 2);
}

function arrow(context: CanvasRenderingContext2D, from: Point, to: Point, color: string): void {
  const angle: number = Math.atan2(to[1] - from[1], to[0] - from[0]);
  context.strokeStyle = color;
  context.fillStyle = color;
  context.lineWidth = 2.5;
  context.beginPath();
  context.moveTo(from[0], from[1]);
  context.lineTo(to[0], to[1]);
  context.stroke();
  context.beginPath();
  context.moveTo(to[0] + 9 * Math.cos(angle), to[1] + 9 * Math.sin(angle));
  context.lineTo(to[0] + 6 * Math.cos(angle + 2), to[1] + 6 * Math.sin(angle + 2));
  context.lineTo(to[0] + 6 * Math.cos(angle - 2), to[1] + 6 * Math.sin(angle - 2));
  context.fill();
}

export function drawGizmo(context: CanvasRenderingContext2D, view: Viewport, frame: Frame, tool: Tool): void {
  const corners: Point[] = [
    [-1, -1],
    [1, -1],
    [1, 1],
    [-1, 1],
  ].map(([hx, hy]: number[]): Point => framePoint(view, frame, (hx * frame.width) / 2, (hy * frame.height) / 2));

  context.save();
  context.strokeStyle = ACCENT;
  context.lineWidth = 1.5;
  context.setLineDash([5, 4]);
  context.beginPath();
  corners.forEach((point: Point): void => context.lineTo(point[0], point[1]));
  context.closePath();
  context.stroke();
  context.setLineDash([]);

  context.fillStyle = "#1f2225";
  if (tool === "select" || tool === "scale") {
    for (const direction of DIRECTIONS) {
      square(context, framePoint(view, frame, (direction.hx * frame.width) / 2, (direction.hy * frame.height) / 2));
    }
  }
  if (tool === "select") {
    const stem: Point = framePoint(view, frame, 0, frame.height / 2);
    const knob: Point = rotateKnob(view, frame);
    context.beginPath();
    context.moveTo(stem[0], stem[1]);
    context.lineTo(knob[0], knob[1]);
    context.stroke();
    circle(context, knob, HANDLE_PX / 2 + 1);
    context.fill();
    context.stroke();
  } else if (tool === "rotate") {
    circle(context, view.toScreen(frame.x, frame.y), ringRadius(view, frame));
    context.lineWidth = 2.5;
    context.stroke();
  } else if (tool === "move") {
    const center: Point = view.toScreen(frame.x, frame.y);
    arrow(context, center, [center[0] + AXIS_PX, center[1]], "#ff5c5c");
    arrow(context, center, [center[0], center[1] - AXIS_PX], "#4cd964");
  }
  context.restore();
}
