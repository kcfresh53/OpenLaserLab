<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import Panel from "$lib/components/ui/Panel.svelte";
  import { device } from "$lib/stores/device.svelte";
  import { machine } from "$lib/stores/machine.svelte";

  const STEPS_MM: readonly number[] = [0.1, 1, 10];
  const JOG_FEED_MM_PER_MIN: number = 3000;

  let step: number = $state(1);
  const disabled: boolean = $derived(!device.connected || device.jobActive);

  function jog(dx: number, dy: number): void {
    const feed: number = Math.min(JOG_FEED_MM_PER_MIN, machine.profile?.maxFeedMmPerMin ?? JOG_FEED_MM_PER_MIN);
    void device.jog(dx * step, dy * step, feed);
  }
</script>

<Panel title="Move the head">
  <div class="pad">
    <button class="up" {disabled} onclick={(): void => jog(0, 1)} aria-label="Jog Y+"><Icon name="up" /></button>
    <button class="left" {disabled} onclick={(): void => jog(-1, 0)} aria-label="Jog X-"><Icon name="left" /></button>
    <button class="mid" {disabled} onclick={(): Promise<void> => device.act("goToOrigin")} title="Go to origin" aria-label="Go to origin"><Icon name="target" /></button>
    <button class="right" {disabled} onclick={(): void => jog(1, 0)} aria-label="Jog X+"><Icon name="right" /></button>
    <button class="down" {disabled} onclick={(): void => jog(0, -1)} aria-label="Jog Y-"><Icon name="down" /></button>
  </div>
  <div class="row">
    {#each STEPS_MM as size (size)}
      <button
        class:active={step === size}
        onclick={(): void => {
          step = size;
        }}>{size} mm</button
      >
    {/each}
  </div>
  <div class="row">
    <button {disabled} onclick={(): Promise<void> => device.act("home")} title="Drive to the limit switches ($H)">Home</button>
    <button {disabled} onclick={(): Promise<void> => device.act("unlock")} title="Clear an alarm ($X)">Unlock</button>
  </div>
  <div class="row">
    <button {disabled} onclick={(): Promise<void> => device.act("setOrigin")} title="Jobs start from the current position">
      Set origin here
    </button>
    <button {disabled} onclick={(): Promise<void> => device.act("clearOrigin")}>Clear origin</button>
  </div>
</Panel>

<style>
  .pad {
    display: grid;
    grid-template-columns: repeat(3, 40px);
    grid-template-areas: ". up ." "left mid right" ". down .";
    justify-content: center;
    gap: 4px;
  }
  .pad button {
    height: 34px;
  }
  .up {
    grid-area: up;
  }
  .left {
    grid-area: left;
  }
  .mid {
    grid-area: mid;
  }
  .right {
    grid-area: right;
  }
  .down {
    grid-area: down;
  }
  .row {
    display: flex;
    gap: 4px;
    margin-top: 8px;
  }
  .row button {
    flex: 1;
  }
  .active {
    border-color: var(--accent);
    background: var(--selection);
  }
</style>
