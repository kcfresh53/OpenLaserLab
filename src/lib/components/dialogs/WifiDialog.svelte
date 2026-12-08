<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import Icon from "$lib/components/ui/Icon.svelte";
  import Modal from "$lib/components/ui/Modal.svelte";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { device } from "$lib/stores/device.svelte";

  /** Restarting and joining usually takes well under this. */
  const PATIENCE_MS: number = 30000;

  let ssid: string = $state("");
  let password: string = $state("");
  let sent: boolean = $state(false);
  let slow: boolean = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  const overUsb: boolean = $derived(device.connected && device.kind === "serial");
  const step: 1 | 2 | 3 = $derived(sent ? 3 : overUsb ? 2 : 1);

  onMount((): void => {
    if (!device.connected) {
      device.kind = "serial";
      void device.refreshPorts();
    }
  });
  onDestroy((): void => clearTimeout(timer));

  function wait(): void {
    clearTimeout(timer);
    slow = false;
    timer = setTimeout((): void => {
      slow = true;
    }, PATIENCE_MS);
  }

  async function send(event: SubmitEvent): Promise<void> {
    event.preventDefault();
    if (ssid && (await device.setupWifi(ssid, password))) {
      password = "";
      sent = true;
      wait();
    }
  }

  async function switchToWifi(): Promise<void> {
    await device.disconnect();
    // The disconnect notice arrives as an event; connect after it.
    device.connected = false;
    device.kind = "network";
    dialogs.close();
    await device.connect();
  }

  async function disconnectNetwork(): Promise<void> {
    await device.disconnect();
    device.connected = false;
    device.kind = "serial";
    await device.refreshPorts();
  }
</script>

<Modal title="Set up WiFi" width={420}>
  <ol class="steps">
    <li class:current={step === 1}>Connect by USB</li>
    <li class:current={step === 2}>Choose network</li>
    <li class:current={step === 3}>Switch to WiFi</li>
  </ol>

  {#if step === 1}
    <p>The engraver has to learn your WiFi password over a cable, once. Plug it into this computer and switch it on.</p>
    {#if device.connected}
      <button onclick={disconnectNetwork}>Disconnect from WiFi first</button>
    {:else}
      <div class="row">
        <select bind:value={device.portPath} aria-label="Serial port">
          {#each device.ports as port (port.path)}
            <option value={port.path}>{port.path.replace("/dev/", "")} · {port.description}</option>
          {:else}
            <option value="">No serial ports found</option>
          {/each}
        </select>
        <button class="icon" onclick={(): Promise<void> => device.refreshPorts()} title="Rescan" aria-label="Rescan">
          <Icon name="refresh" />
        </button>
        <button class="primary" disabled={!device.portPath || device.connecting} onclick={(): Promise<void> => device.connect()}>
          {device.connecting ? "Connecting…" : "Connect"}
        </button>
      </div>
    {/if}
  {:else if step === 2}
    <p>Use a 2.4 GHz network that this computer is also on. The engraver restarts to apply it.</p>
    <form id="wifi" onsubmit={send}>
      <label class="field">
        <span>Network</span>
        <input type="text" bind:value={ssid} autocomplete="off" spellcheck="false" placeholder="WiFi name (SSID)" />
      </label>
      <label class="field">
        <span>Password</span>
        <input type="password" bind:value={password} autocomplete="off" />
      </label>
    </form>
  {:else if device.wifiAddress}
    <p>The engraver joined the network.</p>
    <p class="address">{device.wifiAddress}</p>
    <p>You can unplug the cable after switching. The address is saved in the WiFi tab.</p>
  {:else if device.wifiProblem}
    <p class="error">{device.wifiProblem}</p>
  {:else if slow}
    <p class="error">
      The engraver has not reported an address. Its console messages on the Device tab may say why. If your router lists
      it, type that address in the WiFi tab.
    </p>
  {:else}
    <progress></progress>
    <p>Restarting the engraver and joining {ssid}…</p>
  {/if}

  {#snippet actions()}
    <button onclick={(): void => dialogs.close()}>Close</button>
    {#if step === 2}
      <button class="primary" type="submit" form="wifi" disabled={!ssid}>Send to engraver</button>
    {:else if step === 3 && device.wifiAddress}
      <button class="primary" onclick={switchToWifi}>Connect over WiFi</button>
    {:else if step === 3}
      <button
        onclick={(): void => {
          sent = false;
        }}>Try again</button
      >
      <button
        onclick={(): void => {
          device.wifiProblem = null;
          void device.send("$I");
          wait();
        }}>Check again</button
      >
    {/if}
  {/snippet}
</Modal>

<style>
  .steps {
    display: flex;
    gap: 6px;
    margin: 0 0 14px;
    padding: 0;
    list-style: none;
    counter-reset: step;
  }
  .steps li {
    flex: 1;
    padding-top: 6px;
    border-top: 3px solid var(--border);
    color: var(--text-muted);
    counter-increment: step;
  }
  .steps li::before {
    content: counter(step) ". ";
  }
  .steps li.current {
    border-color: var(--accent);
    color: var(--text);
    font-weight: 600;
  }
  p {
    margin: 0 0 12px;
    line-height: 1.5;
  }
  .row {
    display: flex;
    gap: 6px;
  }
  select {
    flex: 1;
    min-width: 0;
  }
  progress {
    width: 100%;
    margin-bottom: 8px;
    accent-color: var(--accent);
  }
  .address {
    font: 20px ui-monospace, monospace;
    user-select: text;
    -webkit-user-select: text;
  }
  .error {
    color: var(--danger);
  }
</style>
