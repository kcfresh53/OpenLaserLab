<script lang="ts">
  import { isOutsideBed, unionExtent, type Extent } from "$lib/canvas/transforms";
  import Icon from "$lib/components/ui/Icon.svelte";
  import NumberField from "$lib/components/ui/NumberField.svelte";
  import Panel from "$lib/components/ui/Panel.svelte";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { machine } from "$lib/stores/machine.svelte";
  import { operationSupports } from "$lib/stores/operations";
  import { project, type AlignEdge, type ObjectPatch } from "$lib/stores/project.svelte";
  import { ui } from "$lib/stores/ui.svelte";
  import type { MachineProfile } from "$lib/types/machine";
  import type { Operation, SceneObject } from "$lib/types/project";

  const MIN_SIZE_MM: number = 0.1;

  const alignments: readonly (readonly [AlignEdge, string, string])[] = [
    ["left", "alignLeft", "Align left"],
    ["centerX", "alignCenterX", "Center horizontally"],
    ["right", "alignRight", "Align right"],
    ["top", "alignTop", "Align top"],
    ["centerY", "alignCenterY", "Center vertically"],
    ["bottom", "alignBottom", "Align bottom"],
  ];

  function resize(object: SceneObject, widthMm: number, heightMm: number): void {
    if (!ui.lockAspect) {
      project.updateObject(object.id, { widthMm, heightMm });
      return;
    }
    // A perfectly straight line has zero size on one axis; it cannot set a ratio.
    const ratio: number =
      widthMm !== object.widthMm ? widthMm / (object.widthMm || widthMm) : heightMm / (object.heightMm || heightMm);
    project.updateObject(object.id, { widthMm: object.widthMm * ratio, heightMm: object.heightMm * ratio });
  }

  /** Centres the selection as a group; with `fit`, also shrinks it to the bed. */
  function place(profile: MachineProfile, fit: boolean): void {
    const extent: Extent = unionExtent(project.selected);
    const middleX: number = (extent.minX + extent.maxX) / 2;
    const middleY: number = (extent.minY + extent.maxY) / 2;
    const ratio: number = fit
      ? Math.min(
          1,
          profile.bedWidthMm / (extent.maxX - extent.minX),
          profile.bedHeightMm / (extent.maxY - extent.minY),
        )
      : 1;
    project.updateSelected(
      (object: SceneObject): ObjectPatch => ({
        x: profile.bedWidthMm / 2 + (object.x - middleX) * ratio,
        y: profile.bedHeightMm / 2 + (object.y - middleY) * ratio,
        widthMm: object.widthMm * ratio,
        heightMm: object.heightMm * ratio,
      }),
    );
  }

  function changeOperation(event: Event & { currentTarget: HTMLSelectElement }): void {
    const operationId: string = event.currentTarget.value;
    project.updateSelected((): ObjectPatch => ({ operationId }));
    project.selectedOperationId = operationId;
  }
</script>

{#if project.selected.length > 0 && machine.profile}
  {@const profile: MachineProfile = machine.profile}
  {@const object: SceneObject = project.selected[0]}
  {@const single: boolean = project.selected.length === 1}
  <Panel title={single ? "Selected object" : `${project.selected.length} objects selected`}>
    <label class="field">
      <span>Operation</span>
      <select value={object.operationId} onchange={changeOperation}>
        {#each project.operations.filter( (item: Operation): boolean => project.selected.every((chosen: SceneObject): boolean => operationSupports(item, chosen.geometry)), ) as item (item.id)}
          <option value={item.id}>{item.name}</option>
        {/each}
      </select>
    </label>
    {#if single}
      <NumberField label="Center X" unit="mm" step={0.5} value={object.x} onchange={(x: number): void => project.updateObject(object.id, { x })} />
      <NumberField label="Center Y" unit="mm" step={0.5} value={object.y} onchange={(y: number): void => project.updateObject(object.id, { y })} />
      <NumberField
        label="Width"
        unit="mm"
        min={MIN_SIZE_MM}
        value={object.widthMm}
        onchange={(width: number): void => resize(object, width, object.heightMm)}
      />
      <NumberField
        label="Height"
        unit="mm"
        min={MIN_SIZE_MM}
        value={object.heightMm}
        onchange={(height: number): void => resize(object, object.widthMm, height)}
      />
      <label class="check"><input type="checkbox" bind:checked={ui.lockAspect} /> Lock proportions</label>
      <NumberField
        label="Rotation"
        unit="°"
        step={15}
        value={object.rotationDeg}
        onchange={(rotationDeg: number): void => project.updateObject(object.id, { rotationDeg: rotationDeg % 360 })}
      />
    {/if}
    {#if single && object.settingsOverride}
      <p class="note">
        Burns at its own {object.settingsOverride.speedMmPerMin} mm/min and {object.settingsOverride.powerPercent}%.
        <button onclick={(): void => project.updateObject(object.id, { settingsOverride: null })}>
          Use the operation's
        </button>
      </p>
    {/if}
    <div class="icons" aria-label={single ? "Align to bed" : "Align objects"}>
      {#each alignments as [edge, icon, label] (edge)}
        <button
          class="icon"
          title="{label}{single ? ' on the bed' : ''}"
          aria-label={label}
          onclick={(): void => project.align(edge, profile)}><Icon name={icon} /></button
        >
      {/each}
      <button class="icon" title="Mirror horizontally" aria-label="Mirror horizontally" onclick={(): void => project.mirror("x")}>
        <Icon name="mirrorX" />
      </button>
      <button class="icon" title="Mirror vertically" aria-label="Mirror vertically" onclick={(): void => project.mirror("y")}>
        <Icon name="mirrorY" />
      </button>
    </div>
    {#if project.selected.some((item: SceneObject): boolean => isOutsideBed(item, profile))}
      <p>⚠ Part of the selection is outside the work area.</p>
    {/if}
    <div class="actions">
      {#if single && object.text}
        <button onclick={(): void => dialogs.show({ kind: "text", objectId: object.id })}>Edit text</button>
      {/if}
      {#if single && object.geometry.kind === "raster"}
        <button onclick={(): void => dialogs.show({ kind: "trace", objectId: object.id })}>Trace outline</button>
      {/if}
      <button onclick={(): void => place(profile, false)}>Center</button>
      <button onclick={(): void => place(profile, true)}>Fit to bed</button>
      <button onclick={(): void => project.duplicateSelected()} title="⌘D">Duplicate</button>
    </div>
  </Panel>
{/if}

<style>
  .check {
    display: flex;
    gap: 6px;
    align-items: center;
    margin: 2px 0 8px;
    color: var(--text-muted);
  }
  p {
    margin: 8px 0 0;
    color: var(--danger);
  }
  .note {
    color: var(--text-muted);
  }
  .note button {
    margin-top: 4px;
  }
  .icons {
    display: flex;
    justify-content: space-between;
    margin-top: 10px;
  }
  .icons button {
    min-width: 28px;
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 10px;
  }
</style>
