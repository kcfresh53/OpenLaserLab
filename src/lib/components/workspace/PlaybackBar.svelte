<script lang="ts">
  import { onDestroy } from "svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import { job } from "$lib/stores/job.svelte";

  /** A whole job plays back in about this long. */
  const PLAYBACK_MS: number = 12000;

  let playing: boolean = $state(false);
  let frame: number = 0;

  function stop(): void {
    playing = false;
    cancelAnimationFrame(frame);
  }

  function play(): void {
    if (job.shownMoves >= job.moveCount) {
      job.shownMoves = 0;
    }
    playing = true;
    let previous: number = performance.now();
    let position: number = job.shownMoves;
    const step: (now: number) => void = (now: number): void => {
      position = Math.min(job.moveCount, position + (job.moveCount * Math.max(0, now - previous)) / PLAYBACK_MS);
      previous = now;
      job.shownMoves = Math.floor(position);
      if (position >= job.moveCount) {
        playing = false;
      } else {
        frame = requestAnimationFrame(step);
      }
    };
    frame = requestAnimationFrame(step);
  }

  onDestroy(stop);
</script>

<div>
  <button onclick={(): void => (playing ? stop() : play())} aria-label={playing ? "Pause" : "Play the toolpath"}>
    <Icon name={playing ? "pause" : "play"} />
  </button>
  <input
    type="range"
    min="0"
    max={job.moveCount}
    bind:value={job.shownMoves}
    oninput={stop}
    aria-label="Toolpath progress"
  />
</div>

<style>
  div {
    position: absolute;
    left: 40px;
    right: 150px;
    bottom: 12px;
    display: flex;
    gap: 8px;
    align-items: center;
  }
  input {
    flex: 1;
    accent-color: var(--accent);
  }
</style>
