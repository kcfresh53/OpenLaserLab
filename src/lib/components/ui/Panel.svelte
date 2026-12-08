<script lang="ts">
  import type { Snippet } from "svelte";

  interface Props {
    title: string;
    children: Snippet;
  }

  const { title, children }: Props = $props();
</script>

<section>
  <h2>{title}</h2>
  <div class="body">{@render children()}</div>
</section>

<style>
  section {
    border-bottom: 1px solid var(--border);
  }
  h2 {
    margin: 0;
    padding: 8px 12px;
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text-muted);
    background: var(--surface-2);
  }
  .body {
    padding: 8px 12px 12px;
  }
</style>
