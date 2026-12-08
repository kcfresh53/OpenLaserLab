<script lang="ts">
  import { viewport } from "$lib/canvas/viewport.svelte";
  import { notices } from "$lib/stores/notices.svelte";
</script>

<footer>
  <span class="cursor">
    {#if viewport.cursor}
      X {viewport.cursor[0].toFixed(2)} &nbsp; Y {viewport.cursor[1].toFixed(2)} mm
    {:else}
      X — &nbsp; Y — mm
    {/if}
  </span>
  <span>{viewport.zoom.toFixed(1)} px/mm</span>
  <span class="notice" class:error={notices.current?.level === "error"} title={notices.current?.message ?? ""}>
    {notices.current?.message ?? "Drop SVG or image files onto the window to import"}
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
  .notice {
    flex: 1;
    text-align: right;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .error {
    color: var(--danger);
  }
</style>
