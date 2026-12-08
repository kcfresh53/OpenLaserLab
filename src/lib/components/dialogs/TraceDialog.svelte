<script lang="ts">
  import { untrack } from "svelte";
  import Modal from "$lib/components/ui/Modal.svelte";
  import { addTrace, traceOutlines } from "$lib/stores/create";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { project } from "$lib/stores/project.svelte";
  import type { Point, Polyline, VectorGeometry } from "$lib/types/geometry";
  import type { SceneObject } from "$lib/types/project";

  interface Props {
    objectId: string;
  }

  const { objectId }: Props = $props();

  const source: SceneObject | undefined = $derived(
    project.objects.find((item: SceneObject): boolean => item.id === objectId),
  );

  let threshold: number = $state(50);
  let invert: boolean = $state(false);
  let traced: VectorGeometry | null = $state.raw(null);
  let error: string = $state("");
  let latest: number = 0;

  async function trace(object: SceneObject, level: number, inverted: boolean): Promise<void> {
    latest += 1;
    const run: number = latest;
    try {
      const result: VectorGeometry = await traceOutlines(object, level / 100, inverted);
      if (run === latest) {
        traced = result;
        error = "";
      }
    } catch (reason: unknown) {
      if (run === latest) {
        traced = null;
        error = String(reason);
      }
    }
  }

  $effect((): void => {
    const object: SceneObject | undefined = source;
    const level: number = threshold;
    const inverted: boolean = invert;
    if (object) {
      untrack((): void => void trace(object, level, inverted));
    }
  });

  /** SVG path data; SVG's Y axis points down. */
  function pathData(geometry: VectorGeometry | null): string {
    return (geometry?.polylines ?? [])
      .map(
        (line: Polyline): string =>
          `M${line.points.map((point: Point): string => `${point[0].toFixed(3)} ${(-point[1]).toFixed(3)}`).join("L")}Z`,
      )
      .join("");
  }

  function create(): void {
    if (source && traced) {
      addTrace(source, traced);
      dialogs.close();
    }
  }
</script>

<Modal title="Trace outline" width={440}>
  {#if source && source.geometry.kind === "raster"}
    <svg viewBox="{-source.widthMm / 2} {-source.heightMm / 2} {source.widthMm} {source.heightMm}">
      <image
        href={source.geometry.dataUrl}
        x={-source.widthMm / 2}
        y={-source.heightMm / 2}
        width={source.widthMm}
        height={source.heightMm}
        preserveAspectRatio="none"
      />
      <path d={pathData(traced)} />
    </svg>
  {/if}
  <label class="field">
    <span>Threshold</span>
    <input type="range" min="2" max="98" bind:value={threshold} />
    <em>{threshold}%</em>
  </label>
  <label><input type="checkbox" bind:checked={invert} /> Trace the light areas instead</label>
  {#if error}<p>{error}</p>{/if}
  {#snippet actions()}
    <button onclick={(): void => dialogs.close()}>Cancel</button>
    <button class="primary" disabled={!traced} onclick={create}>Add outline</button>
  {/snippet}
</Modal>

<style>
  svg {
    display: block;
    width: 100%;
    max-height: 320px;
    margin-bottom: 12px;
    background: #fff;
    border-radius: 6px;
  }
  image {
    opacity: 0.45;
  }
  path {
    fill: none;
    stroke: #0a7f70;
    stroke-width: 1.5px;
    vector-effect: non-scaling-stroke;
  }
  em {
    font-style: normal;
    color: var(--text-muted);
  }
  p {
    color: var(--danger);
  }
</style>
