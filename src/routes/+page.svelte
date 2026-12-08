<script lang="ts">
  import type { UnlistenFn } from "@tauri-apps/api/event";
  import { onMount, untrack } from "svelte";
  import { onCloseRequested, onDeviceEvent, onFilesDropped, onMenu, setWindowTitle } from "$lib/api/backend";
  import ConnectionPanel from "$lib/components/device/ConnectionPanel.svelte";
  import ConsolePanel from "$lib/components/device/ConsolePanel.svelte";
  import MotionPanel from "$lib/components/device/MotionPanel.svelte";
  import RunPanel from "$lib/components/device/RunPanel.svelte";
  import DialogHost from "$lib/components/dialogs/DialogHost.svelte";
  import StatusBar from "$lib/components/layout/StatusBar.svelte";
  import Toast from "$lib/components/layout/Toast.svelte";
  import Toolbar from "$lib/components/layout/Toolbar.svelte";
  import MachinePanel from "$lib/components/panels/MachinePanel.svelte";
  import ObjectList from "$lib/components/panels/ObjectList.svelte";
  import ObjectProperties from "$lib/components/panels/ObjectProperties.svelte";
  import OperationPanel from "$lib/components/panels/OperationPanel.svelte";
  import PreviewPanel from "$lib/components/panels/PreviewPanel.svelte";
  import PreviewCanvas from "$lib/components/workspace/PreviewCanvas.svelte";
  import WorkspaceCanvas from "$lib/components/workspace/WorkspaceCanvas.svelte";
  import { device } from "$lib/stores/device.svelte";
  import { dialogs } from "$lib/stores/dialogs.svelte";
  import { offerRecovery, projectName, settleChanges, updateRecovery } from "$lib/stores/files.svelte";
  import { importPaths } from "$lib/stores/importer";
  import { machine } from "$lib/stores/machine.svelte";
  import { handleMenu } from "$lib/stores/menu";
  import { notices } from "$lib/stores/notices.svelte";
  import { project } from "$lib/stores/project.svelte";
  import { handleShortcut } from "$lib/stores/shortcuts";
  import { ui } from "$lib/stores/ui.svelte";
  import type { DeviceEvent } from "$lib/types/device";

  /** Quiet period before the recovery copy is written. */
  const RECOVERY_DELAY_MS: number = 1500;

  // Not written until the startup offer to restore has been answered.
  let recoveryReady: boolean = $state(false);

  $effect((): (() => void) | void => {
    void project.objects;
    void project.operations;
    void project.dirty;
    if (recoveryReady) {
      const timer: ReturnType<typeof setTimeout> = setTimeout(
        (): void => untrack((): void => void updateRecovery()),
        RECOVERY_DELAY_MS,
      );
      return (): void => clearTimeout(timer);
    }
  });

  $effect((): void => {
    const title: string = `${projectName()}${project.dirty ? " •" : ""} – OpenLaserLab`;
    setWindowTitle(title).catch((error: unknown): void => notices.error(String(error)));
  });

  async function mayClose(): Promise<boolean> {
    if (device.jobActive) {
      const answer: string | null = await dialogs.ask({
        title: "A job is running",
        message: "Quitting stops the machine.",
        choices: [
          { id: "stay", label: "Keep running", style: "primary" },
          { id: "quit", label: "Stop and quit", style: "danger" },
        ],
      });
      if (answer !== "quit") {
        return false;
      }
    }
    const settled: boolean = await settleChanges();
    if (settled) {
      // Chosen deliberately, so there is nothing to recover next time.
      project.markSaved(project.objects, project.operations);
      await updateRecovery();
    }
    return settled;
  }

  onMount((): (() => void) => {
    const unlisten: UnlistenFn[] = [];
    const report: (error: unknown) => void = (error: unknown): void => notices.error(String(error));
    const keep: (stop: UnlistenFn) => void = (stop: UnlistenFn): void => void unlisten.push(stop);
    device.recall();
    machine
      .load()
      .then(offerRecovery)
      .then((): void => {
        recoveryReady = true;
      })
      .catch(report);
    onCloseRequested(mayClose).then(keep).catch(report);
    onMenu(handleMenu).then(keep).catch(report);
    onFilesDropped((paths: string[]): void => void importPaths(paths))
      .then(keep)
      .catch(report);
    onDeviceEvent((event: DeviceEvent): void => device.handle(event))
      .then(keep)
      .catch(report);
    return (): void => unlisten.forEach((stop: UnlistenFn): void => stop());
  });
</script>

<svelte:window onkeydown={handleShortcut} />

<main>
  <Toolbar />
  <div class="columns">
    <aside>
      <MachinePanel />
      <ObjectList />
    </aside>
    {#if ui.view === "prepare"}
      <WorkspaceCanvas />
    {:else}
      <PreviewCanvas />
    {/if}
    <aside class="right">
      {#if ui.view === "prepare"}
        <ObjectProperties />
        <OperationPanel />
      {:else if ui.view === "preview"}
        <PreviewPanel />
        <OperationPanel />
      {:else}
        <ConnectionPanel />
        <RunPanel />
        <MotionPanel />
        <ConsolePanel />
      {/if}
    </aside>
  </div>
  <StatusBar />
</main>
<DialogHost />
<Toast />

<style>
  main {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    height: 100vh;
  }
  .columns {
    display: grid;
    grid-template-columns: 248px minmax(0, 1fr) 292px;
    min-height: 0;
  }
  aside {
    overflow-y: auto;
    border-right: 1px solid var(--border);
  }
  aside.right {
    border-right: none;
    border-left: 1px solid var(--border);
  }
</style>
