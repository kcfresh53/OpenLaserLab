<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import { viewport } from "$lib/canvas/viewport.svelte";
  import { machine } from "$lib/stores/machine.svelte";

  function fit(): void {
    if (machine.profile) {
      viewport.fit(machine.profile.bedWidthMm, machine.profile.bedHeightMm);
    }
  }
</script>

<div>
  <button class="icon" onclick={(): void => viewport.zoomAt(1.25)} title="Zoom in" aria-label="Zoom in">
    <Icon name="plus" />
  </button>
  <button class="icon" onclick={(): void => viewport.zoomAt(0.8)} title="Zoom out" aria-label="Zoom out">
    <Icon name="minus" />
  </button>
  <button class="icon" onclick={fit} title="Fit bed (F)" aria-label="Fit bed"><Icon name="fit" /></button>
</div>

<style>
  div {
    position: absolute;
    right: 12px;
    bottom: 12px;
    display: flex;
    gap: 2px;
    padding: 3px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 8px;
  }
</style>
