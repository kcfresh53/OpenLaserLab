<script lang="ts">
  import Panel from "$lib/components/ui/Panel.svelte";
  import { device } from "$lib/stores/device.svelte";

  let line: string = $state("");
  let output: HTMLDivElement;

  function submit(event: SubmitEvent): void {
    event.preventDefault();
    if (line.trim()) {
      void device.send(line);
      line = "";
    }
  }

  // Keep the newest line in view.
  $effect((): void => {
    void device.log;
    output.scrollTop = output.scrollHeight;
  });
</script>

<Panel title="Console">
  <div class="output" bind:this={output}>
    {#each device.log as entry (entry.id)}
      <div class:sent={entry.outgoing}>{entry.outgoing ? "› " : ""}{entry.text}</div>
    {/each}
  </div>
  <form onsubmit={submit}>
    <input
      type="text"
      bind:value={line}
      placeholder="GRBL command, e.g. $$"
      disabled={!device.connected || device.jobActive}
    />
  </form>
</Panel>

<style>
  .output {
    height: 160px;
    overflow-y: auto;
    padding: 6px;
    font-family: ui-monospace, monospace;
    font-size: 11px;
    background: #1b1e21;
    border-radius: 4px;
    user-select: text;
    -webkit-user-select: text;
  }
  .sent {
    color: var(--accent);
  }
  input {
    box-sizing: border-box;
    width: 100%;
    margin-top: 6px;
    background: var(--surface-1);
    border: 1px solid var(--border);
    border-radius: 5px;
    padding: 4px 8px;
  }
</style>
