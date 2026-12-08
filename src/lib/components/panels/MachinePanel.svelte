<script lang="ts">
  import NumberField from "$lib/components/ui/NumberField.svelte";
  import Panel from "$lib/components/ui/Panel.svelte";
  import { machine } from "$lib/stores/machine.svelte";
  import type { MachineProfile } from "$lib/types/machine";
</script>

<Panel title="Machine">
  <select
    value={machine.selectedId}
    aria-label="Machine profile"
    onchange={(event: Event & { currentTarget: HTMLSelectElement }): void => machine.select(event.currentTarget.value)}
  >
    {#each machine.profiles as item (item.id)}
      <option value={item.id}>{item.name}</option>
    {/each}
  </select>
  {#if machine.profile}
    {@const profile: MachineProfile = machine.profile}
    <NumberField
      label="Width"
      unit="mm"
      min={10}
      max={2000}
      value={profile.bedWidthMm}
      onchange={(bedWidthMm: number): void => machine.update({ bedWidthMm })}
    />
    <NumberField
      label="Depth"
      unit="mm"
      min={10}
      max={2000}
      value={profile.bedHeightMm}
      onchange={(bedHeightMm: number): void => machine.update({ bedHeightMm })}
    />
    <NumberField
      label="Max speed"
      unit="mm/min"
      min={100}
      max={60000}
      step={100}
      value={profile.maxFeedMmPerMin}
      onchange={(maxFeedMmPerMin: number): void => machine.update({ maxFeedMmPerMin })}
    />
    <label>
      <input
        type="checkbox"
        checked={profile.airAssist}
        onchange={(): void => machine.update({ airAssist: !profile.airAssist })}
      />
      Fan / air assist (M8)
    </label>
  {/if}
</Panel>

<style>
  select {
    width: 100%;
    margin-bottom: 8px;
  }
  label {
    display: flex;
    align-items: center;
    gap: 6px;
    color: var(--text-muted);
  }
</style>
