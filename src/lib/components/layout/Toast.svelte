<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import { notices } from "$lib/stores/notices.svelte";
</script>

{#if notices.current}
  <div class:error={notices.current.level === "error"} role="status">
    {#if notices.current.level === "error"}<Icon name="warning" />{/if}
    <span>{notices.current.message}</span>
    <button class="icon" aria-label="Dismiss" onclick={(): void => notices.clear()}><Icon name="close" /></button>
  </div>
{/if}

<style>
  div {
    position: fixed;
    left: 50%;
    bottom: 66px;
    z-index: 3;
    transform: translateX(-50%);
    display: flex;
    gap: 10px;
    align-items: center;
    max-width: min(560px, 80vw);
    padding: 6px 6px 6px 12px;
    background: var(--surface-2);
    border: 1px solid var(--accent);
    border-radius: 8px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);
  }
  span {
    user-select: text;
    -webkit-user-select: text;
  }
  .error {
    border-color: var(--danger);
  }
  .error > :global(svg) {
    color: var(--danger);
  }
</style>
