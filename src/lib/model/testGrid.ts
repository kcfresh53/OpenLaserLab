// A material test: squares burned at every combination of speed and power.

export interface GridSpec {
  readonly mode: "fill" | "line";
  readonly speedMin: number;
  readonly speedMax: number;
  readonly speedSteps: number;
  readonly powerMin: number;
  readonly powerMax: number;
  readonly powerSteps: number;
  readonly cellMm: number;
  readonly gapMm: number;
}

/** Room kept left of and below the cells for the numbers. */
export const LABEL_MARGIN_MM: number = 12;
export const LABEL_SIZE_MM: number = 2.6;

export function spread(min: number, max: number, steps: number): number[] {
  return Array.from({ length: steps }, (_: unknown, index: number): number =>
    Math.round(steps === 1 ? min : min + ((max - min) * index) / (steps - 1)),
  );
}

export function gridSize(spec: GridSpec): { readonly width: number; readonly height: number } {
  const pitch: number = spec.cellMm + spec.gapMm;
  return {
    width: LABEL_MARGIN_MM + spec.speedSteps * pitch - spec.gapMm,
    height: LABEL_MARGIN_MM + spec.powerSteps * pitch - spec.gapMm,
  };
}
