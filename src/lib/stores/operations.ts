import type { Geometry } from "$lib/types/geometry";
import type { ImageMode, Operation, OperationMode } from "$lib/types/project";

type Preset = Pick<
  Operation,
  "id" | "name" | "color" | "mode" | "speedMmPerMin" | "powerPercent" | "passes"
>;

function preset(values: Preset): Operation {
  return {
    ...values,
    lineIntervalMm: 0.1,
    enabled: true,
    imageMode: "dither",
    invert: false,
    overscanMm: 0,
    scanAngleDeg: 0,
    bidirectional: true,
  };
}

/**
 * Listed in burn order, cutting last so parts stay put while engraving.
 * Values are starting points only; real ones depend on the material.
 */
export const DEFAULT_OPERATIONS: readonly Operation[] = [
  preset({ id: "image", name: "Image engrave", color: "#b57bff", mode: "image", speedMmPerMin: 3000, powerPercent: 50, passes: 1 }),
  preset({ id: "fill", name: "Fill engrave", color: "#ffb020", mode: "fill", speedMmPerMin: 3000, powerPercent: 60, passes: 1 }),
  preset({ id: "line", name: "Line engrave", color: "#3ea6ff", mode: "line", speedMmPerMin: 1500, powerPercent: 40, passes: 1 }),
  preset({ id: "cut", name: "Cut", color: "#ff5c5c", mode: "line", speedMmPerMin: 300, powerPercent: 100, passes: 2 }),
];

export const MODE_LABELS: Readonly<Record<OperationMode, string>> = {
  line: "Line",
  fill: "Fill",
  image: "Image",
};

export const IMAGE_MODE_LABELS: Readonly<Record<ImageMode, string>> = {
  dither: "Dither",
  threshold: "Threshold",
  grayscale: "Grayscale",
};

/** Bitmaps can only be scanned; vectors can only be traced or filled. */
export function operationSupports(operation: Operation, geometry: Geometry): boolean {
  return (operation.mode === "image") === (geometry.kind === "raster");
}
