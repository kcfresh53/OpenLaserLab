import type { Point } from "$lib/types/geometry";
import type { MachineProfile } from "$lib/types/machine";
import type { SceneObject } from "$lib/types/project";

export const DEG_TO_RAD: number = Math.PI / 180;
const EPSILON_MM: number = 0.001;

export interface Extent {
  readonly minX: number;
  readonly minY: number;
  readonly maxX: number;
  readonly maxY: number;
}

/** A rectangle that may be rotated, centred on (x, y). */
export interface Frame {
  readonly x: number;
  readonly y: number;
  readonly width: number;
  readonly height: number;
  readonly rotationDeg: number;
}

export function rotate(x: number, y: number, degrees: number): Point {
  const angle: number = degrees * DEG_TO_RAD;
  return [x * Math.cos(angle) - y * Math.sin(angle), x * Math.sin(angle) + y * Math.cos(angle)];
}

/** Axis-aligned box around a possibly rotated object. */
export function objectExtent(object: SceneObject): Extent {
  const cos: number = Math.abs(Math.cos(object.rotationDeg * DEG_TO_RAD));
  const sin: number = Math.abs(Math.sin(object.rotationDeg * DEG_TO_RAD));
  const halfWidth: number = (object.widthMm * cos + object.heightMm * sin) / 2;
  const halfHeight: number = (object.widthMm * sin + object.heightMm * cos) / 2;
  return {
    minX: object.x - halfWidth,
    minY: object.y - halfHeight,
    maxX: object.x + halfWidth,
    maxY: object.y + halfHeight,
  };
}

export function unionExtent(objects: readonly SceneObject[]): Extent {
  const extents: Extent[] = objects.map(objectExtent);
  return {
    minX: Math.min(...extents.map((item: Extent): number => item.minX)),
    minY: Math.min(...extents.map((item: Extent): number => item.minY)),
    maxX: Math.max(...extents.map((item: Extent): number => item.maxX)),
    maxY: Math.max(...extents.map((item: Extent): number => item.maxY)),
  };
}

/** The box the gizmo wraps: the object itself, or the bounds of a group. */
export function selectionFrame(objects: readonly SceneObject[]): Frame | null {
  if (objects.length === 0) {
    return null;
  }
  if (objects.length === 1) {
    const [only]: readonly SceneObject[] = objects;
    return { x: only.x, y: only.y, width: only.widthMm, height: only.heightMm, rotationDeg: only.rotationDeg };
  }
  const extent: Extent = unionExtent(objects);
  return {
    x: (extent.minX + extent.maxX) / 2,
    y: (extent.minY + extent.maxY) / 2,
    width: extent.maxX - extent.minX,
    height: extent.maxY - extent.minY,
    rotationDeg: 0,
  };
}

export function isOutsideBed(object: SceneObject, profile: MachineProfile): boolean {
  const extent: Extent = objectExtent(object);
  return (
    extent.minX < -EPSILON_MM ||
    extent.minY < -EPSILON_MM ||
    extent.maxX > profile.bedWidthMm + EPSILON_MM ||
    extent.maxY > profile.bedHeightMm + EPSILON_MM
  );
}

/** Topmost visible object under a machine-space point. */
export function hitTest(objects: readonly SceneObject[], point: Point, slackMm: number): SceneObject | null {
  for (let index: number = objects.length - 1; index >= 0; index -= 1) {
    const object: SceneObject = objects[index];
    if (!object.visible) {
      continue;
    }
    const [localX, localY]: Point = rotate(point[0] - object.x, point[1] - object.y, -object.rotationDeg);
    if (
      Math.abs(localX) <= object.widthMm / 2 + slackMm &&
      Math.abs(localY) <= object.heightMm / 2 + slackMm
    ) {
      return object;
    }
  }
  return null;
}
