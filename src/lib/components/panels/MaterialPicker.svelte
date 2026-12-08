<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import { materials, type Material } from "$lib/stores/materials.svelte";
  import { project } from "$lib/stores/project.svelte";
  import type { Operation } from "$lib/types/project";

  interface Props {
    operation: Operation;
  }

  const { operation }: Props = $props();

  let naming: boolean = $state(false);
  let name: string = $state("");

  const usable: readonly Material[] = $derived(
    materials.items.filter((item: Material): boolean => item.mode === operation.mode),
  );
  /** The saved material matching the current settings, if any. */
  const current: Material | undefined = $derived(
    usable.find(
      (item: Material): boolean =>
        item.speedMmPerMin === operation.speedMmPerMin &&
        item.powerPercent === operation.powerPercent &&
        item.passes === operation.passes &&
        (item.mode === "line" || item.lineIntervalMm === operation.lineIntervalMm),
    ),
  );

  function apply(event: Event & { currentTarget: HTMLSelectElement }): void {
    const chosen: Material | undefined = usable.find(
      (item: Material): boolean => item.id === event.currentTarget.value,
    );
    if (chosen) {
      const { speedMmPerMin, powerPercent, passes, lineIntervalMm }: Material = chosen;
      project.updateOperation(operation.id, { speedMmPerMin, powerPercent, passes, lineIntervalMm });
    }
  }

  function save(event: SubmitEvent): void {
    event.preventDefault();
    if (name.trim()) {
      materials.add(name.trim(), operation);
      naming = false;
    }
  }
</script>

{#if naming}
  <form onsubmit={save}>
    <!-- svelte-ignore a11y_autofocus -->
    <input type="text" bind:value={name} placeholder="e.g. 3 mm plywood" aria-label="Material name" autofocus />
    <button class="primary" type="submit" disabled={!name.trim()}>Save</button>
    <button
      type="button"
      onclick={(): void => {
        naming = false;
      }}>Cancel</button
    >
  </form>
{:else}
  <div class="row">
    <select value={current?.id ?? ""} onchange={apply} disabled={usable.length === 0} aria-label="Material preset">
      <option value="" disabled>{usable.length === 0 ? "No saved materials yet" : "Choose a material"}</option>
      {#each usable as item (item.id)}
        <option value={item.id}>{item.name}</option>
      {/each}
    </select>
    {#if current}
      <button class="icon" title="Delete this material" aria-label="Delete {current.name}" onclick={(): void => materials.remove(current.id)}>
        <Icon name="trash" />
      </button>
    {/if}
    <button
      class="icon"
      title="Save these settings as a material"
      aria-label="Save as material"
      onclick={(): void => {
        name = current?.name ?? "";
        naming = true;
      }}><Icon name="save" /></button
    >
  </div>
{/if}

<style>
  .row,
  form {
    display: flex;
    gap: 4px;
    margin-bottom: 10px;
  }
  select,
  input {
    flex: 1;
    min-width: 0;
  }
</style>
