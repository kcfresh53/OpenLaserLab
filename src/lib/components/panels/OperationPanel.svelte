<script lang="ts">
  import NumberField from "$lib/components/ui/NumberField.svelte";
  import Panel from "$lib/components/ui/Panel.svelte";
  import MaterialPicker from "./MaterialPicker.svelte";
  import { machine } from "$lib/stores/machine.svelte";
  import { IMAGE_MODE_LABELS, MODE_LABELS } from "$lib/stores/operations";
  import { project } from "$lib/stores/project.svelte";
  import type { ImageMode, Operation } from "$lib/types/project";

  function update(patch: Partial<Omit<Operation, "id">>): void {
    project.updateOperation(project.selectedOperation.id, patch);
  }
</script>

<Panel title="Operations (burn order)">
  <ul>
    {#each project.operations as operation (operation.id)}
      <li class:selected={operation.id === project.selectedOperationId}>
        <input
          type="checkbox"
          checked={operation.enabled}
          title="Include in job"
          aria-label="Include {operation.name} in job"
          onchange={(): void => project.updateOperation(operation.id, { enabled: !operation.enabled })}
        />
        <span class="swatch" style:background={operation.color}></span>
        <button
          onclick={(): void => {
            project.selectedOperationId = operation.id;
          }}
        >
          <span>{operation.name}</span>
          <small>{operation.speedMmPerMin} mm/min · {operation.powerPercent}%</small>
        </button>
      </li>
    {/each}
  </ul>
</Panel>

<Panel id="operation-settings" title="{project.selectedOperation.name} settings">
  {@const operation: Operation = project.selectedOperation}
  <MaterialPicker {operation} />
  <div class="field">
    <span>Mode</span>
    <output>{MODE_LABELS[operation.mode]}</output>
  </div>
  <div class="field">
    <span>Burn order</span>
    <div class="order">
      <button onclick={(): void => project.reorderOperation(operation.id, -1)}>Earlier</button>
      <button onclick={(): void => project.reorderOperation(operation.id, 1)}>Later</button>
    </div>
  </div>
  {#if operation.mode === "image"}
    <label class="field">
      <span>Shading</span>
      <select
        value={operation.imageMode}
        onchange={(event: Event & { currentTarget: HTMLSelectElement }): void =>
          update({ imageMode: event.currentTarget.value as ImageMode })}
      >
        {#each Object.entries(IMAGE_MODE_LABELS) as [value, label] (value)}
          <option {value}>{label}</option>
        {/each}
      </select>
    </label>
    <label class="field">
      <span>Invert</span>
      <input type="checkbox" checked={operation.invert} onchange={(): void => update({ invert: !operation.invert })} />
    </label>
  {/if}
  <NumberField
    label="Speed"
    unit="mm/min"
    min={1}
    max={machine.profile?.maxFeedMmPerMin}
    step={100}
    value={operation.speedMmPerMin}
    onchange={(speedMmPerMin: number): void => update({ speedMmPerMin })}
  />
  <NumberField
    label="Power"
    unit="%"
    min={0}
    max={100}
    value={operation.powerPercent}
    onchange={(powerPercent: number): void => update({ powerPercent })}
  />
  <NumberField
    label="Passes"
    min={1}
    max={100}
    value={operation.passes}
    onchange={(passes: number): void => update({ passes: Math.round(passes) })}
  />
  {#if operation.mode !== "line"}
    <NumberField
      label="Line interval"
      unit="mm"
      min={0.02}
      max={2}
      step={0.01}
      value={operation.lineIntervalMm}
      onchange={(lineIntervalMm: number): void => update({ lineIntervalMm })}
    />
    <NumberField
      label="Scan angle"
      unit="°"
      min={-180}
      max={180}
      step={15}
      value={operation.scanAngleDeg}
      onchange={(scanAngleDeg: number): void => update({ scanAngleDeg })}
    />
    <NumberField
      label="Overscan"
      unit="mm"
      min={0}
      max={20}
      step={0.5}
      value={operation.overscanMm}
      onchange={(overscanMm: number): void => update({ overscanMm })}
    />
    <label class="field" title="Off burns every line in the same direction, which is slower but can look cleaner">
      <span>Both ways</span>
      <input
        type="checkbox"
        checked={operation.bidirectional}
        onchange={(): void => update({ bidirectional: !operation.bidirectional })}
      />
    </label>
  {/if}
</Panel>

<style>
  ul {
    list-style: none;
    margin: 0 -6px;
    padding: 0;
  }
  li {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 2px 6px;
    border-radius: 4px;
  }
  li.selected {
    background: var(--selection);
  }
  li button {
    flex: 1;
    display: flex;
    justify-content: space-between;
    background: none;
    border: none;
    text-align: left;
  }
  small {
    color: var(--text-muted);
  }
  .order {
    display: flex;
    gap: 4px;
  }
</style>
