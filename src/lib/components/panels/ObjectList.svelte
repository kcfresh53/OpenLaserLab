<script lang="ts">
  import { isOutsideBed } from "$lib/canvas/transforms";
  import Panel from "$lib/components/ui/Panel.svelte";
  import { machine } from "$lib/stores/machine.svelte";
  import { project } from "$lib/stores/project.svelte";
</script>

<Panel title="Objects">
  {#if project.objects.length === 0}
    <p>Nothing on the bed yet.</p>
  {:else}
    <ul>
      {#each project.objects as object (object.id)}
        {@const outside: boolean = machine.profile !== null && isOutsideBed(object, machine.profile)}
        <li class:selected={project.selectedIds.includes(object.id)}>
          <input
            type="checkbox"
            checked={object.visible}
            aria-label="Show {object.name}"
            title="Visible and included in the job"
            onchange={(): void => project.updateObject(object.id, { visible: !object.visible })}
          />
          <span class="swatch" style:background={project.operationById(object.operationId)?.color}></span>
          <button
            class="name"
            title={object.sourcePath}
            onclick={(event: MouseEvent): void => {
              if (event.shiftKey || event.metaKey) {
                project.toggleSelected(object.id);
              } else {
                project.select([object.id]);
              }
            }}
          >
            {object.name}
          </button>
          {#if outside}<span class="warning" title="Outside the work area">⚠</span>{/if}
          <button
            class="remove"
            title="Delete"
            aria-label="Delete {object.name}"
            onclick={(): void => project.remove([object.id])}>×</button
          >
        </li>
      {/each}
    </ul>
  {/if}
</Panel>

<style>
  p {
    margin: 0;
    color: var(--text-muted);
  }
  ul {
    list-style: none;
    margin: 0 -6px;
    padding: 0;
  }
  li {
    display: flex;
    align-items: center;
    gap: 6px;
    padding: 2px 6px;
    border-radius: 4px;
  }
  li.selected {
    background: var(--selection);
  }
  .name,
  .remove {
    background: none;
    border: none;
  }
  .name {
    flex: 1;
    min-width: 0;
    text-align: left;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .remove {
    color: var(--text-muted);
  }
  .warning {
    color: var(--danger);
  }
</style>
