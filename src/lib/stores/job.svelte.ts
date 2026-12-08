import { exportGcode, pickGcodeDestination, previewJob } from "$lib/api/backend";
import type { Geometry } from "$lib/types/geometry";
import type { JobGeometry, JobPreview, JobRequest } from "$lib/types/job";
import type { MachineProfile } from "$lib/types/machine";
import type { SceneObject } from "$lib/types/project";
import { machine } from "./machine.svelte";
import { notices } from "./notices.svelte";
import { project } from "./project.svelte";

export function buildJobRequest(): JobRequest | null {
  const profile: MachineProfile | null = machine.profile;
  if (!profile) {
    return null;
  }
  return {
    profile,
    operations: project.operations,
    objects: project.objects.map((object: SceneObject): JobRequest["objects"][number] => {
      const geometry: Geometry = object.geometry;
      // Rust reloads bitmaps from disk, so the preview image is not sent back.
      const slim: JobGeometry = geometry.kind === "raster" ? { kind: "raster" } : geometry;
      return { ...object, geometry: slim };
    }),
  };
}

class JobStore {
  preview: JobPreview | null = $state.raw(null);
  error: string | null = $state(null);
  busy: boolean = $state(false);
  /** How many moves the preview shows. */
  shownMoves: number = $state(0);
  showTravel: boolean = $state(true);
  private generation: number = 0;

  moveCount: number = $derived((this.preview?.moves.length ?? 0) / 4);

  async refresh(request: JobRequest): Promise<void> {
    this.generation += 1;
    const generation: number = this.generation;
    this.busy = true;
    try {
      const preview: JobPreview = await previewJob(request);
      // A newer request may have started while this one was running.
      if (generation === this.generation) {
        this.preview = preview;
        this.shownMoves = preview.moves.length / 4;
        this.error = null;
      }
    } catch (error: unknown) {
      if (generation === this.generation) {
        this.preview = null;
        this.error = String(error);
      }
    } finally {
      if (generation === this.generation) {
        this.busy = false;
      }
    }
  }

  async export(): Promise<void> {
    const request: JobRequest | null = buildJobRequest();
    if (!request) {
      return;
    }
    try {
      const path: string | null = await pickGcodeDestination();
      if (path) {
        await exportGcode(request, path);
        notices.info(`Saved ${path}`);
      }
    } catch (error: unknown) {
      notices.error(`Export failed: ${String(error)}`);
    }
  }
}

export const job: JobStore = new JobStore();
