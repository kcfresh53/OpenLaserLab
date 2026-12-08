<script lang="ts">
  import { isOutsideBed } from "$lib/canvas/transforms";
  import Icon from "$lib/components/ui/Icon.svelte";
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
          <button
            class="icon"
            title={object.visible ? "Shown and burned. Click to leave out" : "Left out of the job"}
            aria-label="{object.visible ? 'Hide' : 'Show'} {object.name}"
            onclick={(): void => project.updateObject(object.id, { visible: !object.visible })}
          >
            <Icon name={object.visible ? "eye" : "hidden"} size={14} />
          </button>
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
          {#if outside}
            <span class="warning" title="Outside the work area"><Icon name="warning" size={14} /></span>
          {/if}
          <button
            class="icon remove"
            title="Delete"
            aria-label="Delete {object.name}"
            onclick={(): void => project.remove([object.id])}
          >
            <Icon name="trash" size={14} />
          </button>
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
  .name {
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
    visibility: hidden;
  }
  li:hover .remove,
  li.selected .remove,
  .remove:focus-visible {
    visibility: visible;
  }
  .warning {
    color: var(--danger);
  }
</style>
