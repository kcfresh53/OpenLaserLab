<script lang="ts">
  import Icon from "$lib/components/ui/Icon.svelte";
  import { IS_MAC } from "$lib/platform";
  import { device } from "$lib/stores/device.svelte";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { newProject, openFromDialog, projectName, save } from "$lib/stores/files.svelte";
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
  <div class="left">
    {#if !IS_MAC}
      <button class="icon" title="New project (Ctrl+N)" aria-label="New project" onclick={newProject}><Icon name="new" /></button>
      <button class="icon" title="Open project (Ctrl+O)" aria-label="Open project" onclick={openFromDialog}><Icon name="open" /></button>
      <button class="icon" title="Save (Ctrl+S)" aria-label="Save" onclick={(): Promise<boolean> => save()}><Icon name="save" /></button>
    {/if}
    <span class="name" title={project.filePath ?? "Not saved yet"}>
      {projectName()}{#if project.dirty}<span class="dot" title="Unsaved changes">●</span>{/if}
    </span>
  </div>
  <nav>
    {#each tabs as tab (tab.view)}
      <button
        class:primary={ui.view === tab.view}
        title={tab.hint}
        onclick={(): void => {
          ui.view = tab.view;
        }}>{tab.label}</button
      >
    {/each}
  </nav>
  <div class="right">
    {#if device.connected}
      <button class="stop" onclick={(): Promise<void> => device.act("stop")} title="Stop the machine now">
        <Icon name="stop" /> STOP
      </button>
    {/if}
    <button onclick={importFromDialog} disabled={!machine.profile} title="Import SVG, DXF or image ({IS_MAC ? '⌘' : 'Ctrl+'}I)">
      <Icon name="import" /> Import
    </button>
    <button onclick={(): Promise<void> => job.export()} disabled={project.objects.length === 0} title="Save G-code ({IS_MAC ? '⌘' : 'Ctrl+'}E)">
      <Icon name="export" /> G-code
    </button>
    {#if !IS_MAC}
      <button class="icon" title="Keyboard shortcuts (?)" aria-label="Keyboard shortcuts" onclick={(): void => dialogs.show({ kind: "shortcuts" })}>
        <Icon name="help" />
      </button>
    {/if}
  </div>
</header>

<style>
  header {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    gap: 12px;
    align-items: center;
    padding: 0 10px;
    height: 46px;
    background: var(--surface-2);
    border-bottom: 1px solid var(--border);
  }
  div,
  nav {
    display: flex;
    gap: 4px;
    align-items: center;
    min-width: 0;
  }
  .right {
    justify-self: end;
  }
  .right {
    gap: 8px;
  }
  .right button:not(.icon) {
    display: flex;
    gap: 6px;
    align-items: center;
    height: 30px;
    padding: 0 12px 0 10px;
    white-space: nowrap;
  }
  .name {
    margin-left: 6px;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-weight: 600;
  }
  .dot {
    margin-left: 6px;
    font-size: 9px;
    color: var(--accent);
  }
  nav button {
    min-width: 92px;
  }
  .stop {
    background: #c62828;
    border-color: #ff6b60;
    font-weight: 700;
    margin-right: 8px;
  }
</style>
