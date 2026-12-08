// New, open, save, and the safety net for unsaved work.
import {
  loadProject,
  loadRecovery,
  pickProjectDestination,
  pickProjectToOpen,
  saveProject,
  saveRecovery,
} from "$lib/api/backend";
import { parseProject, serializeProject, type ProjectContents } from "$lib/model/projectFile";
import type { MachineProfile } from "$lib/types/machine";
import type { Operation, SceneObject } from "$lib/types/project";
import { dialogs } from "./dialogs.svelte";
import { machine } from "./machine.svelte";
import { notices } from "./notices.svelte";
import { DEFAULT_OPERATIONS } from "./operations";
import { project } from "./project.svelte";
import { ui } from "./ui.svelte";

export function fileName(path: string): string {
  return path.split(/[\\/]/).pop() ?? path;
}

export function projectName(): string {
  return project.filePath ? fileName(project.filePath).replace(/\.olp$/i, "") : "Untitled";
}

function serialized(): string {
  return serializeProject({
    machineId: machine.selectedId,
    operations: project.operations,
    objects: project.objects,
  });
}

function useMachine(id: string): void {
  if (machine.profiles.some((item: MachineProfile): boolean => item.id === id)) {
    machine.select(id);
  }
}

/** Returns false if the project still has unsaved changes the user wants kept. */
export async function settleChanges(): Promise<boolean> {
  if (!project.dirty || (project.objects.length === 0 && project.filePath === null)) {
    return true;
  }
  const answer: string | null = await dialogs.ask({
    title: "Save changes?",
    message: `"${projectName()}" has changes that are not saved.`,
    choices: [
      { id: "discard", label: "Don't save", style: "danger" },
      { id: "cancel", label: "Cancel" },
      { id: "save", label: "Save", style: "primary" },
    ],
  });
  if (answer === "save") {
    return save();
  }
  return answer === "discard";
}

export async function save(chooseName: boolean = false): Promise<boolean> {
  try {
    const path: string | null =
      !chooseName && project.filePath
        ? project.filePath
        : await pickProjectDestination(project.filePath ?? "Untitled.olp");
    if (!path) {
      return false;
    }
    const objects: readonly SceneObject[] = project.objects;
    const operations: readonly Operation[] = project.operations;
    await saveProject(path, serialized());
    project.filePath = path;
    project.markSaved(objects, operations);
    notices.info(`Saved ${fileName(path)}`);
    return true;
  } catch (error: unknown) {
    notices.error(`Could not save: ${String(error)}`);
    return false;
  }
}

export async function openPath(path: string): Promise<void> {
  try {
    const contents: ProjectContents = parseProject(await loadProject(path));
    useMachine(contents.machineId);
    project.load(contents.objects, contents.operations, path);
  } catch (error: unknown) {
    notices.error(`Could not open ${fileName(path)}: ${String(error)}`);
  }
}

export async function openFromDialog(): Promise<void> {
  if (!(await settleChanges())) {
    return;
  }
  const path: string | null = await pickProjectToOpen();
  if (path) {
    await openPath(path);
  }
}

export async function newProject(): Promise<void> {
  if (await settleChanges()) {
    project.load([], DEFAULT_OPERATIONS, null);
    ui.startCard = true;
  }
}

/** Writes or removes the recovery copy to match the current state. */
export async function updateRecovery(): Promise<void> {
  try {
    await saveRecovery(project.dirty && project.objects.length > 0 ? serialized() : null);
  } catch (error: unknown) {
    notices.error(`Could not keep a recovery copy: ${String(error)}`);
  }
}

export async function offerRecovery(): Promise<void> {
  try {
    const text: string | null = await loadRecovery();
    if (!text) {
      return;
    }
    const answer: string | null = await dialogs.ask({
      title: "Restore unsaved work?",
      message: "OpenLaserLab closed while a project had unsaved changes.",
      choices: [
        { id: "discard", label: "Discard", style: "danger" },
        { id: "restore", label: "Restore", style: "primary" },
      ],
    });
    if (answer === "restore") {
      const contents: ProjectContents = parseProject(text);
      useMachine(contents.machineId);
      project.load(contents.objects, contents.operations, null);
      project.markUnsaved();
    } else if (answer === "discard") {
      await saveRecovery(null);
    }
  } catch (error: unknown) {
    notices.error(`Could not restore: ${String(error)}`);
  }
}
