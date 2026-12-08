import { viewport } from "$lib/canvas/viewport.svelte";
import { IS_MAC } from "$lib/platform";
import type { SceneObject } from "$lib/types/project";
import { dialogs } from "./dialogs.svelte";
import { newProject, openFromDialog, save } from "./files.svelte";
import { importFromDialog } from "./importer";
import { job } from "./job.svelte";
import { machine } from "./machine.svelte";
import { project, type ObjectPatch } from "./project.svelte";
import { ui, type Tool } from "./ui.svelte";

const ARROW_DIRECTIONS: Readonly<Record<string, readonly [number, number]>> = {
  ArrowLeft: [-1, 0],
  ArrowRight: [1, 0],
  ArrowUp: [0, 1],
  ArrowDown: [0, -1],
};

/** V selects; M or G moves (Orca and Blender habits); R rotates; S scales. */
const TOOL_KEYS: Readonly<Record<string, Tool>> = {
  v: "select",
  m: "move",
  g: "move",
  r: "rotate",
  s: "scale",
};

export function isTyping(target: EventTarget | null): boolean {
  return (
    target instanceof HTMLSelectElement ||
    target instanceof HTMLTextAreaElement ||
    (target instanceof HTMLInputElement && target.type !== "checkbox" && target.type !== "range")
  );
}

/** Command keys the macOS menu bar handles, so they must not also act here. */
const MENU_KEYS: readonly string[] = ["n", "o", "s", "i", "e", "z", "d", "a"];

/** Shortcuts that edit the project only work where the project is visible. */
function editShortcut(event: KeyboardEvent, key: string, command: boolean): boolean {
  if (command) {
    switch (key) {
      case "z":
        if (event.shiftKey) {
          project.redo();
        } else {
          project.undo();
        }
        return true;
      case "y":
        project.redo();
        return true;
      case "a":
        project.selectAll();
        return true;
      case "c":
        project.copySelected();
        return true;
      case "x":
        project.copySelected();
        project.remove(project.selectedIds);
        return true;
      case "v":
        project.paste();
        return true;
      case "d":
        project.duplicateSelected();
        return true;
      default:
        return false;
    }
  }
  if (key === "t") {
    dialogs.show({ kind: "text", objectId: null });
  } else if (key in TOOL_KEYS) {
    ui.tool = TOOL_KEYS[key];
  } else if (event.key === "Escape") {
    project.select([]);
  } else if (event.key === "Delete" || event.key === "Backspace") {
    project.remove(project.selectedIds);
  } else if (event.key in ARROW_DIRECTIONS && project.selected.length > 0) {
    const step: number = event.shiftKey ? 10 : event.altKey ? 0.1 : 1;
    const [dx, dy]: readonly [number, number] = ARROW_DIRECTIONS[event.key];
    project.updateSelected((object: SceneObject): ObjectPatch => ({ x: object.x + dx * step, y: object.y + dy * step }));
  } else {
    return false;
  }
  return true;
}

/** Shortcuts that work everywhere, even while a field has focus. */
function fileShortcut(event: KeyboardEvent, key: string): boolean {
  switch (key) {
    case "n":
      void newProject();
      return true;
    case "o":
      void openFromDialog();
      return true;
    case "s":
      void save(event.shiftKey);
      return true;
    case "i":
      void importFromDialog();
      return true;
    case "e":
      void job.export();
      return true;
    default:
      return false;
  }
}

export function handleShortcut(event: KeyboardEvent): void {
  // A canvas drag may already have used the key (Escape cancels it).
  if (event.defaultPrevented || dialogs.current) {
    return;
  }
  const command: boolean = event.metaKey || event.ctrlKey;
  const key: string = event.key.toLowerCase();

  if (IS_MAC && event.metaKey && MENU_KEYS.includes(key)) {
    return;
  }
  if (command && fileShortcut(event, key)) {
    event.preventDefault();
    return;
  }
  if (isTyping(event.target)) {
    return;
  }
  if (!command && key === "f" && machine.profile) {
    viewport.fit(machine.profile.bedWidthMm, machine.profile.bedHeightMm);
  } else if (event.key === "?") {
    dialogs.show({ kind: "shortcuts" });
  } else if (ui.view !== "prepare" || !editShortcut(event, key, command)) {
    return;
  }
  event.preventDefault();
}
