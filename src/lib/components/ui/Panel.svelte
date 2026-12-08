<script lang="ts">
  import type { Snippet } from "svelte";
  import Icon from "./Icon.svelte";

  interface Props {
    title: string;
    /** Remembers whether the panel is folded. Defaults to the title. */
    id?: string;
    children: Snippet;
  }

  const { title, id, children }: Props = $props();

  const storageKey: string = $derived(`openlaserlab.panel.${id ?? title}`);
  let folded: boolean = $derived(localStorage.getItem(storageKey) === "folded");

  function toggle(): void {
    folded = !folded;
    localStorage.setItem(storageKey, folded ? "folded" : "open");
  }
</script>

<section>
  <h2>
    <button aria-expanded={!folded} onclick={toggle}>
      <span class="chevron" class:folded><Icon name="chevron" size={14} /></span>
      {title}
    </button>
  </h2>
  {#if !folded}
    <div class="body">{@render children()}</div>
  {/if}
</section>

<style>
  section {
    border-bottom: 1px solid var(--border);
  }
  h2 {
    margin: 0;
    background: var(--surface-2);
  }
  h2 button {
    display: flex;
    align-items: center;
    gap: 4px;
    width: 100%;
    padding: 8px 8px;
    border: none;
    border-radius: 0;
    background: none;
    text-align: left;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text-muted);
  }
  .chevron {
    display: flex;
    transition: transform 0.12s;
  }
  .folded {
    transform: rotate(-90deg);
  }
  .body {
    padding: 8px 12px 12px;
  }
</style>
