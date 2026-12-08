import type { Geometry } from "./geometry";

export type OperationMode = "line" | "fill" | "image";
export type ImageMode = "dither" | "threshold" | "grayscale";

/** How the laser treats every object assigned to it (a "layer"). */
export interface Operation {
  readonly id: string;
  readonly name: string;
  readonly color: string;
  readonly mode: OperationMode;
  readonly speedMmPerMin: number;
  readonly powerPercent: number;
  readonly passes: number;
  /** Distance between scan lines; unused for line mode. */
  readonly lineIntervalMm: number;
  readonly enabled: boolean;
  /** Image mode only. */
  readonly imageMode: ImageMode;
  readonly invert: boolean;
}

export interface SceneObject {
  readonly id: string;
  readonly name: string;
  readonly sourcePath: string;
  /** Centre of the object in machine coordinates. */
  readonly x: number;
  readonly y: number;
  readonly widthMm: number;
  readonly heightMm: number;
  /** Size of `geometry` before any user scaling. */
  readonly baseWidthMm: number;
  readonly baseHeightMm: number;
  /** Counter-clockwise. */
  readonly rotationDeg: number;
  readonly operationId: string;
  readonly visible: boolean;
  readonly geometry: Geometry;
}
