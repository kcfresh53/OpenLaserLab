// Mirrors src-tauri/src/job/mod.rs and src-tauri/src/commands/job.rs.
import type { Polyline } from "./geometry";
import type { MachineProfile } from "./machine";
import type { Operation, SceneObject } from "./project";

export type JobGeometry =
  | { readonly kind: "vector"; readonly polylines: readonly Polyline[] }
  | { readonly kind: "raster"; readonly dataUrl: string };

export interface JobRequest {
  readonly profile: MachineProfile;
  /** Burn order is list order. */
  readonly operations: readonly Operation[];
  readonly objects: readonly (Omit<SceneObject, "geometry"> & { readonly geometry: JobGeometry })[];
}

export interface JobStats {
  readonly burnMm: number;
  readonly travelMm: number;
  readonly seconds: number;
  readonly minX: number;
  readonly minY: number;
  readonly maxX: number;
  readonly maxY: number;
}

export interface JobPreview {
  /** Four numbers per move: x, y, power 0..1 (0 is travel), operation index. */
  readonly moves: readonly number[];
  readonly stats: JobStats;
}
