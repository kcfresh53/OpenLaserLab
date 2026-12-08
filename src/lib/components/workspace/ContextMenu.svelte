<script lang="ts">
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { project } from "$lib/stores/project.svelte";
  import type { SceneObject } from "$lib/types/project";

  interface Props {
    x: number;
    y: number;
    onclose: () => void;
  }

  interface Item {
    readonly label: string;
    readonly keys?: string;
    readonly run: () => void;
  }

  const { x, y, onclose }: Props = $props();

  const items: readonly Item[] = $derived.by((): Item[] => {
    const only: SceneObject | null = project.selected.length === 1 ? project.selected[0] : null;
    if (project.selected.length === 0) {
      return [
        { label: "Paste", keys: "⌘V", run: (): void => project.paste() },
        { label: "Select all", keys: "⌘A", run: (): void => project.selectAll() },
        { label: "Add text…", keys: "T", run: (): void => dialogs.show({ kind: "text", objectId: null }) },
      ];
    }
    const list: Item[] = [];
    if (only?.text) {
      list.push({ label: "Edit text…", run: (): void => dialogs.show({ kind: "text", objectId: only.id }) });
    }
    if (only?.geometry.kind === "raster") {
      list.push({ label: "Trace outline…", run: (): void => dialogs.show({ kind: "trace", objectId: only.id }) });
    }
    list.push(
      { label: "Duplicate", keys: "⌘D", run: (): void => project.duplicateSelected() },
      { label: "Copy", keys: "⌘C", run: (): void => project.copySelected() },
      { label: "Mirror horizontally", run: (): void => project.mirror("x") },
      { label: "Mirror vertically", run: (): void => project.mirror("y") },
      { label: "Delete", keys: "⌫", run: (): void => project.remove(project.selectedIds) },
    );
    return list;
  });
</script>

<svelte:window
  onkeydown={(event: KeyboardEvent): void => {
    if (event.key === "Escape") {
      onclose();
    }
  }}
  onpointerdown={(event: PointerEvent): void => {
    if (!(event.target instanceof Element && event.target.closest(".context-menu"))) {
      onclose();
    }
  }}
/>

<ul class="context-menu" style:left="{x}px" style:top="{y}px" role="menu">
  {#each items as item (item.label)}
    <li role="none">
      <button
        role="menuitem"
        onclick={(): void => {
          onclose();
          item.run();
        }}
      >
        <span>{item.label}</span><small>{item.keys ?? ""}</small>
      </button>
    </li>
  {/each}
</ul>

<style>
  ul {
    position: absolute;
    z-index: 2;
    min-width: 180px;
    margin: 0;
    padding: 4px;
    list-style: none;
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 8px;
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.4);
  }
  button {
    display: flex;
    justify-content: space-between;
    gap: 16px;
    width: 100%;
    background: none;
    border: none;
    text-align: left;
  }
  button:hover {
    background: var(--selection);
  }
  small {
    color: var(--text-muted);
  }
</style>
