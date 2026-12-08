// Pure math for dragging the selection. Every function maps the objects as they
// were when the drag began to their new values, so rounding never accumulates.
import type { ObjectPatch } from "$lib/stores/project.svelte";
import type { Point } from "$lib/types/geometry";
import type { SceneObject } from "$lib/types/project";
import { rotate, type Frame } from "./transforms";

const MIN_SIZE_MM: number = 0.1;
const SNAP_DEG: number = 15;

export type Patches = ReadonlyMap<string, ObjectPatch>;

/** -1, 0 or 1 on each axis, in the frame's local space (Y up). */
export interface HandleDirection {
  readonly hx: -1 | 0 | 1;
  readonly hy: -1 | 0 | 1;
}

function patches(objects: readonly SceneObject[], change: (object: SceneObject) => ObjectPatch): Patches {
  return new Map(objects.map((object: SceneObject): [string, ObjectPatch] => [object.id, change(object)]));
}

export function moveBy(objects: readonly SceneObject[], dx: number, dy: number): Patches {
  return patches(objects, (object: SceneObject): ObjectPatch => ({ x: object.x + dx, y: object.y + dy }));
}

function angleTo(frame: Frame, point: Point): number {
  return (Math.atan2(point[1] - frame.y, point[0] - frame.x) * 180) / Math.PI;
}

/** Rotates about the frame centre; `snap` steps the angle in 15° increments. */
export function rotateBy(
  objects: readonly SceneObject[],
  frame: Frame,
  start: Point,
  current: Point,
  snap: boolean,
): Patches {
  let delta: number = angleTo(frame, current) - angleTo(frame, start);
  if (snap) {
    // For one object, snap its final angle; for a group, snap the turn.
    const base: number = objects.length === 1 ? objects[0].rotationDeg : 0;
    delta = Math.round((base + delta) / SNAP_DEG) * SNAP_DEG - base;
  }
  return patches(objects, (object: SceneObject): ObjectPatch => {
    const [dx, dy]: Point = rotate(object.x - frame.x, object.y - frame.y, delta);
    return { x: frame.x + dx, y: frame.y + dy, rotationDeg: (object.rotationDeg + delta + 360) % 360 };
  });
}

export function scaleBy(
  objects: readonly SceneObject[],
  frame: Frame,
  handle: HandleDirection,
  pointer: Point,
  options: { readonly uniform: boolean; readonly fromCenter: boolean },
): Patches {
  const { hx, hy }: HandleDirection = handle;
  const [px, py]: Point = rotate(pointer[0] - frame.x, pointer[1] - frame.y, -frame.rotationDeg);
  // The point that stays put: the opposite handle, or the centre.
  const ax: number = options.fromCenter ? 0 : (-hx * frame.width) / 2;
  const ay: number = options.fromCenter ? 0 : (-hy * frame.height) / 2;
  // Vector from the anchor to the handle before dragging.
  const spanX: number = (hx * frame.width) / 2 - ax;
  const spanY: number = (hy * frame.height) / 2 - ay;

  const minimum: (size: number) => number = (size: number): number => (size > 0 ? MIN_SIZE_MM / size : 1);
  let sx: number = spanX !== 0 ? Math.max(minimum(frame.width), (px - ax) / spanX) : 1;
  let sy: number = spanY !== 0 ? Math.max(minimum(frame.height), (py - ay) / spanY) : 1;

  // A group cannot stretch unevenly: rotated members would have to shear.
  if (options.uniform || objects.length > 1) {
    const length: number = spanX * spanX + spanY * spanY;
    const factor: number =
      length > 0
        ? Math.max(
            minimum(Math.max(frame.width, frame.height)),
            ((px - ax) * spanX + (py - ay) * spanY) / length,
          )
        : 1;
    sx = factor;
    sy = factor;
  }

  return patches(objects, (object: SceneObject): ObjectPatch => {
    const [lx, ly]: Point = rotate(object.x - frame.x, object.y - frame.y, -frame.rotationDeg);
    const [dx, dy]: Point = rotate(ax + (lx - ax) * sx, ay + (ly - ay) * sy, frame.rotationDeg);
    return {
      x: frame.x + dx,
      y: frame.y + dy,
      widthMm: object.widthMm * sx,
      heightMm: object.heightMm * sy,
    };
  });
}
