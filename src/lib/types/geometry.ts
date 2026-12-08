// Mirrors src-tauri/src/geometry.rs and src-tauri/src/import/mod.rs.

/** [x, y] in millimetres, Y up. */
export type Point = readonly [number, number];

export interface Polyline {
  readonly points: readonly Point[];
  readonly closed: boolean;
}

export interface VectorGeometry {
  readonly kind: "vector";
  readonly polylines: readonly Polyline[];
}

export interface RasterGeometry {
  readonly kind: "raster";
  readonly dataUrl: string;
  readonly pixelWidth: number;
  readonly pixelHeight: number;
}

export type Geometry = VectorGeometry | RasterGeometry;

export interface ImportedObject {
  readonly name: string;
  readonly sourcePath: string;
  readonly widthMm: number;
  readonly heightMm: number;
  readonly geometry: Geometry;
  readonly warnings: readonly string[];
}
