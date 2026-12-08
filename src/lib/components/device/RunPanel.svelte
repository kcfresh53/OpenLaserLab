<script lang="ts">
  import Panel from "$lib/components/ui/Panel.svelte";
  import { device, type JobProgress } from "$lib/stores/device.svelte";
  import { job } from "$lib/stores/job.svelte";

  const POINTER_PERCENT: number = 1;

  let confirming: boolean = $state(false);
  const ready: boolean = $derived(device.connected && !device.jobActive && job.preview !== null);

  function start(): void {
    confirming = false;
    void device.start();
  }
</script>

<Panel title="Run job">
  <div class="row">
    <button disabled={!ready} onclick={(): Promise<void> => device.frame(0)} title="Trace the job's outline, laser off">
      Frame
    </button>
    <button
      disabled={!ready}
      onclick={(): Promise<void> => device.frame(POINTER_PERCENT)}
      title="Trace the outline with the laser at 1 % so you can see it. Wear eye protection."
    >
      Frame with dot ({POINTER_PERCENT}%)
    </button>
  </div>

  {#if confirming && ready}
    <p>
      The laser will fire. Check the material, close the lid and stay with the machine.
      {#if !device.homed}<br /><strong>The machine has not been homed since connecting.</strong>{/if}
    </p>
    <div class="row">
      <button class="go" onclick={start}>Start burning</button>
      <button
        onclick={(): void => {
          confirming = false;
        }}>Cancel</button
      >
    </div>
  {:else}
    <div class="row">
      <button
        class="go"
        disabled={!ready}
        onclick={(): void => {
          confirming = true;
        }}>Start…</button
      >
      {#if device.progress?.state === "paused"}
        <button onclick={(): Promise<void> => device.act("resume")}>Resume</button>
      {:else}
        <button disabled={!device.jobActive} onclick={(): Promise<void> => device.act("pause")}>Pause</button>
      {/if}
      <button disabled={!device.connected} onclick={(): Promise<void> => device.act("stop")}>Stop</button>
    </div>
  {/if}

  {#if device.progress}
    {@const progress: JobProgress = device.progress}
    <progress value={progress.done} max={progress.total}></progress>
    <p>{progress.state} · {progress.done} / {progress.total} lines {progress.message ?? ""}</p>
  {/if}
  {#if job.error}<p class="error">{job.error}</p>{/if}
</Panel>

<style>
  .row {
    display: flex;
    gap: 4px;
    margin-bottom: 8px;
  }
  .row button {
    flex: 1;
  }
  .go:not(:disabled) {
    background: var(--accent);
    border-color: var(--accent);
    color: #06231f;
    font-weight: 600;
  }
  progress {
    width: 100%;
    accent-color: var(--accent);
  }
  p {
    margin: 4px 0 8px;
    color: var(--text-muted);
  }
  .error {
    color: var(--danger);
  }
</style>
