<script lang="ts">
  import Modal from "$lib/components/ui/Modal.svelte";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { device } from "$lib/stores/device.svelte";

  let ssid: string = $state("");
  let password: string = $state("");

  async function send(): Promise<void> {
    await device.setupWifi(ssid, password);
    dialogs.close();
  }
</script>

<Modal title="Join the engraver to WiFi">
  <p>
    Sends your network name and password to the engraver over the current connection. It must be a 2.4 GHz network. Once
    it joins, its address appears in the console and is filled in under WiFi.
  </p>
  <label class="field">
    <span>Network</span>
    <input type="text" bind:value={ssid} autocomplete="off" spellcheck="false" />
  </label>
  <label class="field">
    <span>Password</span>
    <input type="password" bind:value={password} autocomplete="off" />
  </label>
  {#snippet actions()}
    <button onclick={(): void => dialogs.close()}>Cancel</button>
    <button class="primary" disabled={!ssid || !device.connected} onclick={send}>Send to engraver</button>
  {/snippet}
</Modal>

<style>
  p {
    margin: 0 0 12px;
    line-height: 1.5;
    color: var(--text-muted);
  }
</style>
