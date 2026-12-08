<script lang="ts">
  import { device } from "$lib/stores/device.svelte";
  import { importFromDialog } from "$lib/stores/importer";
  import { job } from "$lib/stores/job.svelte";
  import { machine } from "$lib/stores/machine.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { ui, type View } from "$lib/stores/ui.svelte";

  interface Tab {
    readonly view: View;
    readonly label: string;
    readonly hint: string;
  }

  const tabs: readonly Tab[] = [
    { view: "prepare", label: "Prepare", hint: "Arrange artwork on the bed" },
    { view: "preview", label: "Preview", hint: "See the toolpath before burning" },
    { view: "device", label: "Device", hint: "Connect to the laser and run the job" },
  ];
</script>

<header>
  <strong>OpenLaserLab</strong>
  <nav>
    {#each tabs as tab (tab.view)}
      <button
        class:active={ui.view === tab.view}
        title={tab.hint}
        onclick={(): void => {
          ui.view = tab.view;
        }}>{tab.label}</button
      >
    {/each}
  </nav>
  <div>
    {#if device.connected}
      <button class="stop" onclick={(): Promise<void> => device.act("stop")} title="Stop the machine now">
        ■ STOP
      </button>
    {/if}
    <button onclick={importFromDialog} disabled={!machine.profile} title="Import SVG or image (⌘O)">Import</button>
    <button onclick={(): Promise<void> => job.export()} disabled={project.objects.length === 0} title="Save G-code (⌘E)">
      Export G-code
    </button>
  </div>
</header>

<style>
  header {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    padding: 0 12px;
    height: 44px;
    background: var(--surface-2);
    border-bottom: 1px solid var(--border);
  }
  nav,
  div {
    display: flex;
    gap: 4px;
  }
  div {
    justify-self: end;
  }
  nav button {
    min-width: 92px;
  }
  nav button.active {
    background: var(--accent);
    border-color: var(--accent);
    color: #06231f;
    font-weight: 600;
  }
  .stop {
    background: #c62828;
    border-color: #ff6b60;
    font-weight: 700;
    margin-right: 8px;
  }
</style>
