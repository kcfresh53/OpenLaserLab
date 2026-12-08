<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import { addShape } from "$lib/stores/create";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { openFromDialog } from "$lib/stores/files.svelte";
  import { importFromDialog } from "$lib/stores/importer";
</script>

<div>
  <p>Drop SVG, DXF or image files here</p>
  <div class="actions">
    <button class="primary" onclick={importFromDialog}><Icon name="import" /> Import</button>
    <button onclick={(): void => dialogs.show({ kind: "text", objectId: null })}><Icon name="text" /> Text</button>
    <button onclick={(): void => addShape("rectangle")}><Icon name="shapes" /> Shape</button>
    <button onclick={openFromDialog}><Icon name="open" /> Open project</button>
  </div>
</div>

<style>
  div:not(.actions) {
    position: absolute;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    padding: 16px 20px;
    text-align: center;
    white-space: nowrap;
    background: var(--surface-2);
    border: 1px dashed var(--border);
    border-radius: 10px;
  }
  p {
    margin: 0 0 12px;
    color: var(--text-muted);
  }
  .actions {
    display: flex;
    gap: 6px;
  }
  button {
    display: flex;
    gap: 6px;
    align-items: center;
  }
</style>
