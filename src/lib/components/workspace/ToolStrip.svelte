<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import { SHAPE_NAMES, type ShapeKind } from "$lib/model/shapes";
  import { addShape } from "$lib/stores/create";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { ui, type Tool } from "$lib/stores/ui.svelte";

  interface ToolButton {
    readonly tool: Tool;
    readonly label: string;
  }

  const tools: readonly ToolButton[] = [
    { tool: "select", label: "Select (V)" },
    { tool: "move", label: "Move (M or G)" },
    { tool: "rotate", label: "Rotate (R)" },
    { tool: "scale", label: "Scale (S)" },
  ];

  const shapes: readonly ShapeKind[] = Object.keys(SHAPE_NAMES) as ShapeKind[];
  let shapesOpen: boolean = $state(false);
</script>

<div class="strip">
  <div class="group">
    {#each tools as item (item.tool)}
      <button
        class="icon"
        class:active={ui.tool === item.tool}
        title={item.label}
        aria-label={item.label}
        onclick={(): void => {
          ui.tool = item.tool;
        }}><Icon name={item.tool} size={18} /></button
      >
    {/each}
  </div>

  <div class="group">
    <button
      class="icon"
      title="Add text (T)"
      aria-label="Add text"
      onclick={(): void => dialogs.show({ kind: "text", objectId: null })}><Icon name="text" size={18} /></button
    >
    <div class="flyout-anchor">
      <button
        class="icon"
        title="Add a shape"
        aria-label="Add a shape"
        aria-expanded={shapesOpen}
        onclick={(): void => {
          shapesOpen = !shapesOpen;
        }}><Icon name="shapes" size={18} /></button
      >
      {#if shapesOpen}
        <div class="flyout">
          {#each shapes as shape (shape)}
            <button
              class="icon"
              title={SHAPE_NAMES[shape]}
              aria-label={SHAPE_NAMES[shape]}
              onclick={(): void => {
                shapesOpen = false;
                addShape(shape);
              }}><Icon name={shape} size={18} /></button
            >
          {/each}
        </div>
      {/if}
    </div>
    <button
      class="icon"
      title="Material test grid"
      aria-label="Material test grid"
      onclick={(): void => dialogs.show({ kind: "testGrid" })}><Icon name="grid" size={18} /></button
    >
  </div>

  <div class="group">
    <button
      class="icon"
      class:active={ui.snap}
      title="Snap to bed and objects (hold ⌘ to skip once)"
      aria-label="Snapping"
      aria-pressed={ui.snap}
      onclick={(): void => {
        ui.snap = !ui.snap;
      }}><Icon name="snap" size={18} /></button
    >
    <button class="icon" title="Undo (⌘Z)" aria-label="Undo" disabled={!project.canUndo} onclick={(): void => project.undo()}>
      <Icon name="undo" size={18} />
    </button>
    <button class="icon" title="Redo (⇧⌘Z)" aria-label="Redo" disabled={!project.canRedo} onclick={(): void => project.redo()}>
      <Icon name="redo" size={18} />
    </button>
  </div>
</div>

<style>
  .strip {
    position: absolute;
    left: 32px;
    top: 32px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .group {
    display: flex;
    flex-direction: column;
    gap: 2px;
    padding: 3px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 8px;
  }
  .flyout-anchor {
    position: relative;
  }
  .flyout {
    position: absolute;
    left: 40px;
    top: -4px;
    z-index: 1;
    display: flex;
    gap: 2px;
    padding: 3px;
    background: var(--surface-2);
    border: 1px solid var(--border);
    border-radius: 8px;
  }
  button {
    width: 30px;
    height: 30px;
  }
</style>
