<script lang="ts">
  import Panel from "$lib/components/ui/Panel.svelte";
  import { job } from "$lib/stores/job.svelte";
  import type { JobStats } from "$lib/types/job";

  function duration(seconds: number): string {
    const total: number = Math.ceil(seconds);
    const hours: number = Math.floor(total / 3600);
    const minutes: number = Math.floor((total % 3600) / 60);
    return hours > 0 ? `${hours} h ${minutes} min` : `${minutes} min ${total % 60} s`;
  }
</script>

<Panel title="Job">
  {#if job.preview}
    {@const stats: JobStats = job.preview.stats}
    <dl>
      <dt>Time (at least)</dt>
      <dd>{duration(stats.seconds)}</dd>
      <dt>Burn distance</dt>
      <dd>{(stats.burnMm / 1000).toFixed(2)} m</dd>
      <dt>Travel</dt>
      <dd>{(stats.travelMm / 1000).toFixed(2)} m</dd>
      <dt>Size</dt>
      <dd>{(stats.maxX - stats.minX).toFixed(1)} × {(stats.maxY - stats.minY).toFixed(1)} mm</dd>
      <dt>From origin</dt>
      <dd>X {stats.minX.toFixed(1)}, Y {stats.minY.toFixed(1)}</dd>
    </dl>
    <label><input type="checkbox" bind:checked={job.showTravel} /> Show travel moves</label>
  {:else}
    <p>{job.busy ? "Working…" : (job.error ?? "No job yet.")}</p>
  {/if}
  <button onclick={(): Promise<void> => job.export()} disabled={!job.preview}>Export G-code</button>
</Panel>

<style>
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 12px;
    margin: 0 0 10px;
  }
  dt {
    color: var(--text-muted);
  }
  dd {
    margin: 0;
    text-align: right;
  }
  label {
    display: flex;
    gap: 6px;
    align-items: center;
    margin-bottom: 10px;
  }
  p {
    margin: 0 0 10px;
    color: var(--text-muted);
  }
</style>
