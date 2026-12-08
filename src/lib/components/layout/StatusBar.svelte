<script lang="ts">
  import { viewport } from "$lib/canvas/viewport.svelte";
  import { device } from "$lib/stores/device.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { ui, type Tool } from "$lib/stores/ui.svelte";

  const TOOL_HINTS: Readonly<Record<Tool, string>> = {
    select: "Click or drag a box to select. Drag an object to move it. Right-click for more.",
    move: "Drag the arrows or the object. Shift keeps one axis, ⌘ ignores snapping.",
    rotate: "Drag the ring. Shift snaps to 15°.",
    scale: "Drag a handle. Shift toggles proportions, Option scales from the centre.",
  };

  const hint: string = $derived(
    ui.view === "prepare"
      ? project.objects.length === 0
        ? "Press ? for keyboard shortcuts"
        : TOOL_HINTS[ui.tool]
      : ui.view === "preview"
        ? "Coloured lines burn, grey lines are travel. Drag to pan."
        : "Frame the job before starting it.",
  );
</script>

<footer>
  <span class="cursor">
    {#if viewport.cursor}
      X {viewport.cursor[0].toFixed(2)} &nbsp; Y {viewport.cursor[1].toFixed(2)} mm
    {:else}
      X — &nbsp; Y — mm
    {/if}
  </span>
  <span class="hint">{hint}</span>
  <span class="link" class:online={device.connected}>
    {device.connected ? `Connected · ${device.status || "…"}` : "Not connected"}
  </span>
</footer>

<style>
  footer {
    display: flex;
    gap: 20px;
    align-items: center;
    height: 26px;
    padding: 0 12px;
    font-size: 11px;
    color: var(--text-muted);
    background: var(--surface-2);
    border-top: 1px solid var(--border);
    font-variant-numeric: tabular-nums;
  }
  .cursor {
    min-width: 170px;
  }
  .hint {
    flex: 1;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .link::before {
    content: "";
    display: inline-block;
    width: 7px;
    height: 7px;
    margin-right: 6px;
    border-radius: 50%;
    background: var(--border);
  }
  .online::before {
    background: var(--accent);
  }
</style>
