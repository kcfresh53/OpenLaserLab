<script lang="ts">
  import { project } from "$lib/stores/project.svelte";
  import { ui, type Tool } from "$lib/stores/ui.svelte";

  interface ToolButton {
    readonly tool: Tool;
    readonly icon: string;
    readonly label: string;
  }

  const tools: readonly ToolButton[] = [
    { tool: "select", icon: "➤", label: "Select (V)" },
    { tool: "move", icon: "✥", label: "Move (M or G). Shift keeps one axis" },
    { tool: "rotate", icon: "⟳", label: "Rotate (R). Shift snaps to 15°" },
    { tool: "scale", icon: "⤢", label: "Scale (S). Shift toggles proportions, Option scales from centre" },
  ];
</script>

<div>
  {#each tools as item (item.tool)}
    <button
      class:active={ui.tool === item.tool}
      title={item.label}
      aria-label={item.label}
      onclick={(): void => {
        ui.tool = item.tool;
      }}>{item.icon}</button
    >
  {/each}
  <button class="gap" title="Undo (⌘Z)" aria-label="Undo" disabled={!project.canUndo} onclick={(): void => project.undo()}>↶</button>
  <button title="Redo (⇧⌘Z)" aria-label="Redo" disabled={!project.canRedo} onclick={(): void => project.redo()}>↷</button>
</div>

<style>
  div {
    position: absolute;
    left: 32px;
    top: 32px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  button {
    width: 32px;
    height: 32px;
    padding: 0;
    font-size: 15px;
  }
  button.active {
    background: var(--accent);
    border-color: var(--accent);
    color: #06231f;
  }
  .gap {
    margin-top: 10px;
  }
</style>
