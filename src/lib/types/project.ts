import type { Geometry } from "./geometry";

/** Mirrors `TextSpec` in src-tauri/src/import/text.rs. */
export interface TextSpec {
  readonly text: string;
  readonly fontFamily: string;
  readonly sizeMm: number;
  readonly bold: boolean;
  readonly italic: boolean;
}

/** Speed and power for one object, in place of its operation's. */
export interface SettingsOverride {
  readonly speedMmPerMin: number;
  readonly powerPercent: number;
}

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
  /** Fill and image modes: run-up past each end of a scan line. */
  readonly overscanMm: number;
  readonly scanAngleDeg: number;
  readonly bidirectional: boolean;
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
  /** Mirroring is applied before rotation. */
  readonly mirrorX: boolean;
  readonly mirrorY: boolean;
  readonly settingsOverride: SettingsOverride | null;
  /** Present for text objects, so they stay editable. */
  readonly text: TextSpec | null;
  readonly operationId: string;
  readonly visible: boolean;
  readonly geometry: Geometry;
}
