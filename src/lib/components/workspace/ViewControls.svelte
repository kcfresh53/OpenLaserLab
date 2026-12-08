<script lang="ts">
  import { viewport } from "$lib/canvas/viewport.svelte";
  import { machine } from "$lib/stores/machine.svelte";

  function fit(): void {
    if (machine.profile) {
      viewport.fit(machine.profile.bedWidthMm, machine.profile.bedHeightMm);
    }
  }
</script>

<div>
  <button onclick={(): void => viewport.zoomAt(1.25)} title="Zoom in">+</button>
  <button onclick={(): void => viewport.zoomAt(0.8)} title="Zoom out">−</button>
  <button onclick={fit} title="Fit bed (F)">Fit</button>
</div>

<style>
  div {
    position: absolute;
    right: 12px;
    bottom: 12px;
    display: flex;
    gap: 4px;
  }
  button {
    min-width: 32px;
  }
</style>
