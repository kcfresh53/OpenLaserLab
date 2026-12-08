<script lang="ts">
  import { onMount } from "svelte";
  import { previewFile } from "$lib/api/backend";
  import { drawBed, drawRulers } from "$lib/canvas/drawBed";
  import { drawToolpath } from "$lib/canvas/drawToolpath";
  import { prepareContext } from "$lib/canvas/surface";
  import { Viewport } from "$lib/canvas/viewport.svelte";
  import Modal from "$lib/components/ui/Modal.svelte";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { device } from "$lib/stores/device.svelte";
  import { fileName } from "$lib/stores/files.svelte";
  import { machine } from "$lib/stores/machine.svelte";
  import { project } from "$lib/stores/project.svelte";
  import type { JobPreview } from "$lib/types/job";
  import type { MachineProfile } from "$lib/types/machine";

  interface Props {
    path: string;
  }

  const { path }: Props = $props();
  const SIZE_PX: number = 360;

  let canvas: HTMLCanvasElement;
  let preview: JobPreview | null = $state.raw(null);
  let error: string = $state("");

  const outside: boolean = $derived.by((): boolean => {
    const profile: MachineProfile | null = machine.profile;
    const stats: JobPreview["stats"] | undefined = preview?.stats;
    return (
      profile !== null &&
      stats !== undefined &&
      (stats.minX < -0.001 ||
        stats.minY < -0.001 ||
        stats.maxX > profile.bedWidthMm + 0.001 ||
        stats.maxY > profile.bedHeightMm + 0.001)
    );
  });

  async function load(profile: MachineProfile): Promise<void> {
    try {
      preview = await previewFile(path, profile);
    } catch (reason: unknown) {
      error = String(reason);
      return;
    }
    const view: Viewport = new Viewport();
    view.width = SIZE_PX;
    view.height = SIZE_PX;
    view.fit(profile.bedWidthMm, profile.bedHeightMm);
    canvas.width = SIZE_PX * window.devicePixelRatio;
    canvas.height = SIZE_PX * window.devicePixelRatio;
    const context: CanvasRenderingContext2D | null = prepareContext(canvas, view);
    if (context) {
      drawBed(context, view, profile);
      drawToolpath(context, view, preview.moves, preview.moves.length / 4, project.operations, true);
      drawRulers(context, view);
    }
  }

  onMount((): void => {
    if (machine.profile) {
      void load(machine.profile);
    }
  });

  function run(): void {
    dialogs.close();
    void device.runFile(path);
  }
</script>

<Modal title="Run {fileName(path)}" width={400}>
  <canvas bind:this={canvas} style:width="{SIZE_PX}px" style:height="{SIZE_PX}px"></canvas>
  {#if preview}
    <p>
      {(preview.stats.maxX - preview.stats.minX).toFixed(1)} × {(preview.stats.maxY - preview.stats.minY).toFixed(1)} mm,
      at least {Math.ceil(preview.stats.seconds / 60)} min. The file's own speeds and power are used.
    </p>
    {#if outside}<p class="error">Parts of this file are outside the work area of the selected machine.</p>{/if}
    <p>The laser will fire. Check the material, close the lid and stay with the machine.</p>
  {/if}
  {#if error}<p class="error">{error}</p>{/if}
  {#snippet actions()}
    <button onclick={(): void => dialogs.close()}>Cancel</button>
    <button class="primary" disabled={!preview || outside || !device.connected || device.jobActive} onclick={run}>
      Start burning
    </button>
  {/snippet}
</Modal>

<style>
  canvas {
    display: block;
    background: var(--canvas);
    border-radius: 6px;
  }
  p {
    margin: 10px 0 0;
    color: var(--text-muted);
  }
  .error {
    color: var(--danger);
  }
</style>
