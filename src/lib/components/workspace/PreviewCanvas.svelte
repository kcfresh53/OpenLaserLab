<script lang="ts">
  import { onMount, untrack } from "svelte";
  import { drawBed, drawRulers } from "$lib/canvas/drawBed";
  import { drawHead, drawToolpath } from "$lib/canvas/drawToolpath";
  import { attachSurface, localPoint, prepareContext } from "$lib/canvas/surface";
  import { viewport } from "$lib/canvas/viewport.svelte";
  import { device } from "$lib/stores/device.svelte";
  import { buildJobRequest, job } from "$lib/stores/job.svelte";
  import { machine } from "$lib/stores/machine.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { Point } from "$lib/types/geometry";
  import type { JobRequest } from "$lib/types/job";
  import type { MachineProfile } from "$lib/types/machine";
  import ViewControls from "./ViewControls.svelte";

  let container: HTMLDivElement;
  let canvas: HTMLCanvasElement;
  let last: Point | null = null;

  function onPointerMove(event: PointerEvent): void {
    const screen: Point = localPoint(canvas, event);
    viewport.cursor = viewport.toMachine(screen[0], screen[1]);
    if (last) {
      viewport.panBy(screen[0] - last[0], screen[1] - last[1]);
      last = screen;
    }
  }

  // Regenerate whenever the project or machine changes.
  $effect((): void => {
    const request: JobRequest | null = buildJobRequest();
    if (request) {
      untrack((): void => void job.refresh(request));
    }
  });

  $effect((): void => {
    const profile: MachineProfile | null = machine.profile;
    const size: number = viewport.width * viewport.height;
    if (profile && size > 0) {
      untrack((): void => viewport.autoFit(profile.bedWidthMm, profile.bedHeightMm));
    }
  });

  $effect((): void => {
    const profile: MachineProfile | null = machine.profile;
    const context: CanvasRenderingContext2D | null = profile ? prepareContext(canvas, viewport) : null;
    if (!profile || !context) {
      return;
    }
    drawBed(context, viewport, profile);
    if (job.preview) {
      drawToolpath(context, viewport, job.preview.moves, job.shownMoves, project.operations, job.showTravel);
    }
    if (ui.view === "device" && device.position) {
      drawHead(context, viewport, device.position);
    }
    drawRulers(context, viewport);
  });

  onMount((): (() => void) => attachSurface(container, canvas, viewport));
</script>

<div class="workspace" bind:this={container}>
  <canvas
    bind:this={canvas}
    onpointerdown={(event: PointerEvent): void => {
      canvas.setPointerCapture(event.pointerId);
      last = localPoint(canvas, event);
    }}
    onpointermove={onPointerMove}
    onpointerup={(): void => {
      last = null;
    }}
    onpointerleave={(): void => {
      viewport.cursor = null;
    }}
  ></canvas>
  {#if ui.view === "preview" && job.preview}
    <input
      type="range"
      min="0"
      max={job.moveCount}
      bind:value={job.shownMoves}
      aria-label="Toolpath progress"
    />
  {/if}
  {#if job.error || job.busy}
    <p class:error={job.error}>{job.error ?? "Generating toolpath…"}</p>
  {/if}
  <ViewControls />
</div>

<style>
  .workspace {
    position: relative;
    min-width: 0;
    min-height: 0;
    overflow: hidden;
    background: #1f2225;
  }
  canvas {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    touch-action: none;
    cursor: grab;
  }
  input {
    position: absolute;
    left: 40px;
    right: 150px;
    bottom: 16px;
    width: calc(100% - 190px);
    accent-color: var(--accent);
  }
  p {
    position: absolute;
    top: 30px;
    left: 40px;
    right: 12px;
    margin: 0;
    color: var(--text-muted);
  }
  p.error {
    color: var(--danger);
  }
</style>
