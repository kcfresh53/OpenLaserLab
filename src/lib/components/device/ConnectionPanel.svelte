<script lang="ts">
  import { onMount } from "svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Panel from "$lib/components/ui/Panel.svelte";
  import { device } from "$lib/stores/device.svelte";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { machine } from "$lib/stores/machine.svelte";
  import type { MachineProfile } from "$lib/types/machine";

  const SETTING_LASER_MODE: number = 32;
  const SETTING_TRAVEL_X: number = 130;
  const SETTING_TRAVEL_Y: number = 131;

  const reportedProfile: MachineProfile | undefined = $derived(
    machine.profiles.find((item: MachineProfile): boolean => item.reportedName === device.reportedName),
  );
  const travelX: number | undefined = $derived(device.settings[SETTING_TRAVEL_X]);
  const travelY: number | undefined = $derived(device.settings[SETTING_TRAVEL_Y]);
  const sizeDiffers: boolean = $derived(
    travelX !== undefined &&
      travelY !== undefined &&
      machine.profile !== null &&
      (travelX !== machine.profile.bedWidthMm || travelY !== machine.profile.bedHeightMm),
  );

  onMount((): void => {
    if (!device.connected) {
      void device.refreshPorts();
    }
  });
</script>

<Panel title="Connection">
  <div class="row tabs">
    <button
      class:active={device.kind === "serial"}
      disabled={device.connected}
      onclick={(): void => {
        device.kind = "serial";
      }}>USB / Bluetooth</button
    >
    <button
      class:active={device.kind === "network"}
      disabled={device.connected}
      onclick={(): void => {
        device.kind = "network";
      }}>WiFi</button
    >
  </div>
  {#if device.kind === "serial"}
    <div class="row">
      <select bind:value={device.portPath} disabled={device.connected} aria-label="Serial port">
        {#each device.ports as port (port.path)}
          <option value={port.path}>{port.path.replace("/dev/", "")} · {port.description}</option>
        {:else}
          <option value="">No serial ports found</option>
        {/each}
      </select>
      <button class="icon" onclick={(): Promise<void> => device.refreshPorts()} disabled={device.connected} title="Rescan" aria-label="Rescan">
        <Icon name="refresh" />
      </button>
    </div>
  {:else}
    <div class="row">
      <input
        type="text"
        bind:value={device.host}
        disabled={device.connected}
        placeholder="IP address, e.g. 192.168.1.40"
        aria-label="Engraver address"
        spellcheck="false"
      />
    </div>
  {/if}
  {#if device.connected}
    <button onclick={(): Promise<void> => device.disconnect()}>Disconnect</button>
  {:else}
    <button
      class="primary"
      onclick={(): Promise<void> => device.connect()}
      disabled={device.connecting || !(device.kind === "serial" ? device.portPath : device.host.trim())}
    >
      {device.connecting ? "Connecting…" : "Connect"}
    </button>
    {#if device.kind === "serial" && device.ports.length === 0}
      <p>Plug in the engraver and switch it on, then rescan. It may need the WCH CH340 driver.</p>
    {/if}
  {/if}
  {#if device.kind === "network" || device.connected}
    <button class="setup" onclick={(): void => dialogs.show({ kind: "wifi" })}>
      <Icon name="wifi" /> Set up WiFi…
    </button>
  {/if}

  {#if device.connected}
    <dl>
      <dt>State</dt>
      <dd>{device.status || "Waiting for reply…"}</dd>
      <dt>Position</dt>
      <dd>{device.position ? `X ${device.position.x.toFixed(2)}  Y ${device.position.y.toFixed(2)}` : "—"}</dd>
      {#if device.reportedName}
        <dt>Board</dt>
        <dd>{device.reportedName}</dd>
      {/if}
      {#if travelX !== undefined && travelY !== undefined}
        <dt>Travel</dt>
        <dd>{travelX} × {travelY} mm</dd>
      {/if}
    </dl>
    {#if device.settings[SETTING_LASER_MODE] === 0}
      <p class="warning">Laser mode is off on this machine. Jobs are blocked until it is on.</p>
      <button onclick={(): Promise<void> => device.act("enableLaserMode")}>Turn on laser mode ($32=1)</button>
    {/if}
    {#if reportedProfile && reportedProfile.id !== machine.selectedId}
      <button onclick={(): void => machine.select(reportedProfile.id)}>Use {reportedProfile.name} profile</button>
    {/if}
    {#if sizeDiffers && travelX !== undefined && travelY !== undefined}
      <button onclick={(): void => machine.update({ bedWidthMm: travelX, bedHeightMm: travelY })}>
        Use machine's size for the bed
      </button>
    {/if}
  {/if}
</Panel>

<style>
  .row {
    display: flex;
    gap: 4px;
    margin-bottom: 8px;
  }
  select,
  input {
    flex: 1;
    min-width: 0;
  }
  .tabs button {
    flex: 1;
  }
  .setup {
    display: flex;
    gap: 6px;
    align-items: center;
    justify-content: center;
    width: 100%;
    margin-top: 8px;
  }
  dl {
    display: grid;
    grid-template-columns: auto 1fr;
    gap: 4px 12px;
  }
  dt {
    color: var(--text-muted);
  }
  dd {
    margin: 0;
    text-align: right;
    white-space: pre;
  }
  p {
    color: var(--text-muted);
  }
  .warning {
    color: var(--danger);
  }
</style>
