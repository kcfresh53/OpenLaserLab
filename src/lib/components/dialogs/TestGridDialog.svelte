<script lang="ts">
  import Modal from "$lib/components/ui/Modal.svelte";
  import NumberField from "$lib/components/ui/NumberField.svelte";
  import { gridSize, type GridSpec } from "$lib/model/testGrid";
  import { addTestGrid } from "$lib/stores/create";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { machine } from "$lib/stores/machine.svelte";

  let spec: GridSpec = $state.raw({
    mode: "fill",
    speedMin: 1000,
    speedMax: 4000,
    speedSteps: 4,
    powerMin: 20,
    powerMax: 80,
    powerSteps: 4,
    cellMm: 10,
    gapMm: 3,
  });
  let error: string = $state("");
  let busy: boolean = $state(false);

  const size: { readonly width: number; readonly height: number } = $derived(gridSize(spec));
  const tooBig: boolean = $derived(
    machine.profile !== null &&
      (size.width > machine.profile.bedWidthMm || size.height > machine.profile.bedHeightMm),
  );

  function update(patch: Partial<GridSpec>): void {
    spec = { ...spec, ...patch };
  }

  async function create(): Promise<void> {
    busy = true;
    try {
      await addTestGrid(spec);
      dialogs.close();
    } catch (reason: unknown) {
      error = String(reason);
    }
    busy = false;
  }
</script>

<Modal title="Material test grid">
  <p>
    Burns one square for every speed and power, with labels, so you can pick the best result for a material. The squares
    keep their own speed and power.
  </p>
  <label class="field">
    <span>Squares are</span>
    <select
      value={spec.mode}
      onchange={(event: Event & { currentTarget: HTMLSelectElement }): void =>
        update({ mode: event.currentTarget.value as GridSpec["mode"] })}
    >
      <option value="fill">Filled (engraving)</option>
      <option value="line">Outlines (cutting)</option>
    </select>
  </label>
  <h3>Speed (columns)</h3>
  <NumberField label="From" unit="mm/min" min={10} max={20000} step={100} value={spec.speedMin} onchange={(speedMin: number): void => update({ speedMin })} />
  <NumberField label="To" unit="mm/min" min={10} max={20000} step={100} value={spec.speedMax} onchange={(speedMax: number): void => update({ speedMax })} />
  <NumberField label="Columns" min={1} max={10} value={spec.speedSteps} onchange={(steps: number): void => update({ speedSteps: Math.round(steps) })} />
  <h3>Power (rows)</h3>
  <NumberField label="From" unit="%" min={1} max={100} value={spec.powerMin} onchange={(powerMin: number): void => update({ powerMin })} />
  <NumberField label="To" unit="%" min={1} max={100} value={spec.powerMax} onchange={(powerMax: number): void => update({ powerMax })} />
  <NumberField label="Rows" min={1} max={10} value={spec.powerSteps} onchange={(steps: number): void => update({ powerSteps: Math.round(steps) })} />
  <h3>Layout</h3>
  <NumberField label="Square" unit="mm" min={3} max={50} value={spec.cellMm} onchange={(cellMm: number): void => update({ cellMm })} />
  <NumberField label="Gap" unit="mm" min={1} max={20} value={spec.gapMm} onchange={(gapMm: number): void => update({ gapMm })} />
  <p class:error={tooBig}>
    Total size {size.width.toFixed(0)} × {size.height.toFixed(0)} mm{tooBig ? ", which does not fit on the bed" : ""}.
    Labels use the Line engrave settings.
  </p>
  {#if error}<p class="error">{error}</p>{/if}
  {#snippet actions()}
    <button onclick={(): void => dialogs.close()}>Cancel</button>
    <button class="primary" disabled={tooBig || busy} onclick={create}>Add to bed</button>
  {/snippet}
</Modal>

<style>
  p {
    margin: 0 0 10px;
    line-height: 1.5;
    color: var(--text-muted);
  }
  h3 {
    margin: 10px 0 6px;
    font-size: 12px;
  }
  .error {
    color: var(--danger);
  }
</style>
