// Lines a dragged selection up with the bed and with other objects.
import type { MachineProfile } from "$lib/types/machine";
import type { SceneObject } from "$lib/types/project";
import { objectExtent, type Extent } from "./transforms";

export interface Guides {
  readonly x: number | null;
  readonly y: number | null;
}

export interface SnapResult {
  readonly dx: number;
  readonly dy: number;
  readonly guides: Guides;
}

export interface SnapTargets {
  readonly x: readonly number[];
  readonly y: readonly number[];
}

export function snapTargets(others: readonly SceneObject[], profile: MachineProfile): SnapTargets {
  const extents: Extent[] = others.filter((item: SceneObject): boolean => item.visible).map(objectExtent);
  return {
    x: [
      0,
      profile.bedWidthMm / 2,
      profile.bedWidthMm,
      ...extents.flatMap((item: Extent): number[] => [item.minX, (item.minX + item.maxX) / 2, item.maxX]),
    ],
    y: [
      0,
      profile.bedHeightMm / 2,
      profile.bedHeightMm,
      ...extents.flatMap((item: Extent): number[] => [item.minY, (item.minY + item.maxY) / 2, item.maxY]),
    ],
  };
}

/** The smallest correction that puts one of `edges` on one of `targets`. */
function nearest(
  edges: readonly number[],
  targets: readonly number[],
  tolerance: number,
): { readonly shift: number; readonly guide: number | null } {
  let shift: number = 0;
  let guide: number | null = null;
  let best: number = tolerance;
  for (const edge of edges) {
    for (const target of targets) {
      const distance: number = Math.abs(target - edge);
      if (distance <= best) {
        best = distance;
        shift = target - edge;
        guide = target;
      }
    }
  }
  return { shift, guide };
}

/** Adjusts a move of (dx, dy) for a selection that started at `extent`. */
export function snapMove(
  extent: Extent,
  dx: number,
  dy: number,
  targets: SnapTargets,
  tolerance: number,
): SnapResult {
  const x: { shift: number; guide: number | null } = nearest(
    [extent.minX + dx, (extent.minX + extent.maxX) / 2 + dx, extent.maxX + dx],
    targets.x,
    tolerance,
  );
  const y: { shift: number; guide: number | null } = nearest(
    [extent.minY + dy, (extent.minY + extent.maxY) / 2 + dy, extent.maxY + dy],
    targets.y,
    tolerance,
  );
  return { dx: dx + x.shift, dy: dy + y.shift, guides: { x: x.guide, y: y.guide } };
}
